//! Native PDF viewing (Hayro) and annotation saving (lopdf).

use anyhow::{anyhow, bail};
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_interpret::util::TransformExt;
use hayro::hayro_syntax::{
    Pdf,
    object::{Array, Dict, Name, String as PdfString},
};
use hayro::kurbo::{Affine, Point, Rect};
use lopdf::{Dictionary, Object, Stream, StringFormat, dictionary};
use std::collections::BTreeMap;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Annotation positions are normalized: `(0.0, 0.0)` is the top-left corner of the page as
/// rendered (after its crop box and rotation) and `(1.0, 1.0)` the bottom-right, matching the
/// layout of the rendered page.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub enum Annotation {
    /// Freehand stroke through the given points.
    Ink(Vec<(f32, f32)>),
    /// Translucent rectangle between opposite corners.
    Highlight { start: (f32, f32), end: (f32, f32) },
    /// Sticky note anchored to the page.
    Note { at: (f32, f32), text: String },
}

/// One rendered page, stored in GPUI's BGRA pixel format.
pub struct PdfPage {
    pub bgra: Vec<u8>,
    /// Image width in pixels.
    pub width: u16,
    /// Image height in pixels.
    pub height: u16,
    pub width_points: f32,
    pub height_points: f32,
}

/// An opened PDF file, kept read-only; edits go to copies through [`Self::save_copy`].
pub struct PdfDocument {
    path: PathBuf,
    bytes: Arc<Vec<u8>>,
    page_count: usize,
    notes: BTreeMap<usize, Vec<String>>,
}

const MAX_FILE_BYTES: u64 = 64 << 20;
const MAX_RENDER_PIXELS: f32 = 6_000_000.0;
pub const MAX_RENDER_EDGE: f32 = 4096.0;
pub const INK_WIDTH: f32 = 2.5;
pub const NOTE_SIZE: f32 = 18.0;
pub const INK_COLOR: u32 = 0xd73747;

impl PdfDocument {
    /// Open a local PDF file, rejecting files that are missing, empty, too large, damaged or
    /// encrypted.
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let name = path.display();
        let file = std::fs::File::open(path)?;
        let length = file.metadata()?.len();
        let too_large = || {
            anyhow!(
                "{name} is too large to open (over {} MiB)",
                MAX_FILE_BYTES >> 20
            )
        };
        if length > MAX_FILE_BYTES {
            return Err(too_large());
        }
        let mut bytes = Vec::with_capacity(length as usize);
        file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(too_large());
        }
        if !bytes
            .windows(5)
            .take(1 << 10)
            .any(|window| window == b"%PDF-")
        {
            bail!("{name} is not a PDF");
        }
        if lopdf::Document::load_metadata_mem(&bytes).is_ok_and(|metadata| metadata.encrypted) {
            bail!("{name} is encrypted, and password-protected PDFs are not supported");
        }
        let bytes = Arc::new(bytes);
        let pdf = parse_pdf(bytes.clone(), path)?;
        let mut notes = BTreeMap::new();
        for (index, page) in pdf.pages().iter().enumerate() {
            let Some(annotations) = page.raw().get::<Array<'_>>(b"Annots") else {
                continue;
            };
            let texts: Vec<_> = annotations
                .iter::<Dict<'_>>()
                .filter(|item| {
                    item.get::<Name<'_>>(b"Subtype")
                        .is_some_and(|name| name.as_str() == "Text")
                })
                .filter_map(|item| item.get::<PdfString<'_>>(b"Contents"))
                .filter_map(|value| {
                    lopdf::decode_text_string(&Object::string_literal(value.as_bytes())).ok()
                })
                .collect();
            if !texts.is_empty() {
                notes.insert(index, texts);
            }
        }
        let page_count = pdf.pages().iter().len();
        anyhow::ensure!(page_count > 0, "PDF has no pages");
        Ok(Self {
            path: path.to_path_buf(),
            bytes,
            page_count,
            notes,
        })
    }

    pub fn page_count(&self) -> usize {
        self.page_count
    }

    pub fn page_notes(&self, index: usize) -> &[String] {
        self.notes
            .get(&index)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// Render at the requested physical width, bounded on both dimensions and area.
    pub fn render_page(&self, index: usize, width: u32) -> anyhow::Result<PdfPage> {
        // Hayro retains decoded streams on its page objects. Discard the parser
        // after rendering so browsing a long PDF doesn't accumulate these streams.
        let pdf = parse_pdf(self.bytes.clone(), &self.path)?;
        let page = get_page(&pdf, index)?;
        let (page_width, page_height) = page.render_dimensions();
        anyhow::ensure!(
            page_width.is_finite()
                && page_height.is_finite()
                && page_width >= 1.0
                && page_height >= 1.0,
            "page has invalid dimensions"
        );
        let scale = (width as f32 / page_width)
            .min(MAX_RENDER_EDGE / page_width.max(page_height))
            .min((MAX_RENDER_PIXELS / (page_width * page_height)).sqrt());
        anyhow::ensure!(
            page_width * scale >= 1.0 && page_height * scale >= 1.0,
            "page has an unsupported aspect ratio"
        );
        let pixmap = hayro::render(
            page,
            &hayro::RenderCache::new(),
            &InterpreterSettings::default(),
            &hayro::RenderSettings::default(),
            &hayro::PixmapSettings {
                x_scale: scale,
                y_scale: scale,
                bg_color: hayro::vello_cpu::color::palette::css::WHITE,
            },
        );
        let (width, height) = (pixmap.width(), pixmap.height());
        let mut bgra =
            pixmap.take_rgba8(hayro::vello_cpu::peniko::ImageAlphaType::AlphaPremultiplied);
        for pixel in bgra.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Ok(PdfPage {
            bgra,
            width,
            height,
            width_points: page_width,
            height_points: page_height,
        })
    }

    /// Write a copy of the document with `annotations` (by zero-based page) added, keeping all
    /// existing content and annotations. A file that already exists at `destination` is replaced.
    pub fn save_copy(
        &self,
        destination: &Path,
        annotations: &BTreeMap<usize, Vec<Annotation>>,
    ) -> anyhow::Result<()> {
        let source = std::fs::canonicalize(&self.path).unwrap_or_else(|_| self.path.clone());
        if is_same_path(&source, &canonical_destination(destination)?)
            || same_file::is_same_file(&source, destination).unwrap_or(false)
        {
            bail!(
                "Saving would overwrite the original PDF {}; choose a different file name",
                self.path.display()
            );
        }
        let mut document = lopdf::Document::load_mem(&self.bytes)?;
        anyhow::ensure!(
            !document.is_encrypted() && !document.was_encrypted(),
            "encrypted PDFs cannot be edited"
        );
        let pdf = parse_pdf(self.bytes.clone(), &self.path)?;
        let pages = document.get_pages();
        for (&index, items) in annotations {
            let page = get_page(&pdf, index)?;
            let page_id = *pages
                .get(&(index as u32 + 1))
                .ok_or_else(|| anyhow!("Page {} does not exist", index + 1))?;
            let (width, height) = page.render_dimensions();
            let to_user = page.initial_transform(true).to_kurbo().inverse();
            let mut annots = match document.get_dictionary(page_id)?.get(b"Annots") {
                Ok(Object::Array(items)) => items.clone(),
                Ok(Object::Reference(id)) => document.get_object(*id)?.as_array()?.clone(),
                _ => Vec::new(),
            };
            for item in items {
                let Some(object) = item.write(&mut document, &to_user, width, height) else {
                    continue;
                };
                annots.push(Object::Reference(document.add_object(object)));
            }
            document
                .get_dictionary_mut(page_id)?
                .set(b"Annots", Object::Array(annots));
        }
        write_atomically(destination, |writer| document.save_to(writer))
    }
}

fn parse_pdf(bytes: Arc<Vec<u8>>, path: &Path) -> anyhow::Result<Pdf> {
    let name = path.display();
    Pdf::new(bytes).map_err(|error| match error {
        hayro::hayro_syntax::LoadPdfError::Decryption(_) => {
            anyhow!("{name} is encrypted, and password-protected PDFs are not supported")
        }
        hayro::hayro_syntax::LoadPdfError::Invalid => anyhow!("{name} is not a valid PDF"),
    })
}

fn get_page(pdf: &Pdf, index: usize) -> anyhow::Result<&hayro::hayro_syntax::page::Page<'_>> {
    pdf.pages()
        .get(index)
        .ok_or_else(|| anyhow!("Page {} does not exist", index + 1))
}

impl Annotation {
    /// Build the PDF annotation dictionary, mapped from normalized into page user space.
    fn write(
        &self,
        document: &mut lopdf::Document,
        to_user: &Affine,
        width: f32,
        height: f32,
    ) -> Option<Object> {
        let user = |point: (f32, f32)| {
            *to_user
                * Point::new(
                    clean(point.0) * f64::from(width),
                    clean(point.1) * f64::from(height),
                )
        };
        let [_, r, g, b] = INK_COLOR.to_be_bytes();
        let ink = [r, g, b].map(|component| f64::from(component) / 255.);
        let real = |value: f64| Object::Real((value * 100.0).round() / 100.0);
        let (rect, mut dict, content, resources) = match self {
            Self::Ink(stroke) => {
                let points: Vec<Point> = stroke.iter().map(|&point| user(point)).collect();
                let [first, ..] = points.as_slice() else {
                    return None;
                };
                let mut rect = Rect::from_points(*first, *first);
                for point in &points[1..] {
                    rect = rect.union_pt(*point);
                }
                let radius = f64::from(INK_WIDTH) / 2.0;
                let rect = rect.inflate(radius, radius);
                // A lone point is repeated so the round cap leaves a dot.
                let mut path = format!("{} {} m ", number(first.x), number(first.y));
                let repeat = (points.len() == 1).then_some(first);
                for point in points.iter().skip(1).chain(repeat) {
                    path.push_str(&format!("{} {} l ", number(point.x), number(point.y)));
                }
                (
                    rect,
                    dictionary! {
                        "Subtype" => "Ink",
                        "C" => ink.map(real).to_vec(),
                        "InkList" => Object::Array(vec![Object::Array(
                            points
                                .iter()
                                .flat_map(|point| [real(point.x), real(point.y)])
                                .collect::<Vec<_>>(),
                        )]),
                    },
                    format!(
                        "{:.3} {:.3} {:.3} RG {INK_WIDTH} w 1 J 1 j {path}S",
                        ink[0], ink[1], ink[2]
                    ),
                    Dictionary::new(),
                )
            }
            Self::Highlight { start, end } => {
                let rect = Rect::from_points(user(*start), user(*end));
                if rect.width() < 0.1 || rect.height() < 0.1 {
                    return None;
                }
                let (x0, y0, x1, y1) = (rect.x0, rect.y0, rect.x1, rect.y1);
                (
                    rect,
                    dictionary! {
                        "Subtype" => "Highlight",
                        "C" => vec![Object::from(1.0), Object::from(1.0), Object::from(0.0)],
                        "QuadPoints" => Object::Array(
                            [(x0, y1), (x1, y1), (x0, y0), (x1, y0)]
                                .into_iter()
                                .flat_map(|(x, y)| [real(x), real(y)])
                                .collect::<Vec<_>>(),
                        ),
                    },
                    format!(
                        "/GS0 gs 1 1 0 rg {x0} {y0} {} {} re f",
                        number(rect.width()),
                        number(rect.height())
                    ),
                    dictionary! {
                        "ExtGState" => dictionary! {
                            "GS0" => dictionary! {
                                "Type" => "ExtGState",
                                "ca" => 0.35,
                                "CA" => 0.35,
                                "BM" => "Multiply",
                            },
                        },
                    },
                )
            }
            Self::Note { at, text } => {
                let note_width = (NOTE_SIZE / width).min(1.);
                let note_height = (NOTE_SIZE / height).min(1.);
                let x = at.0.clamp(0., 1. - note_width);
                let y = at.1.clamp(0., 1. - note_height);
                let rect = Rect::from_points(user((x, y)), user((x + note_width, y + note_height)));
                let mut lines = format!(
                    "{} 0 0 {} {} {} cm 1 0.82 0 rg 0 0 18 18 re f 0.55 0.35 0 RG 1 w 0.5 0.5 17 17 re S",
                    number(rect.width() / 18.),
                    number(rect.height() / 18.),
                    number(rect.x0),
                    number(rect.y0)
                );
                for y in [5.0, 9.0, 13.0] {
                    lines.push_str(&format!(" 4 {y} m 14 {y} l S"));
                }
                (
                    rect,
                    dictionary! {
                        "Subtype" => "Text",
                        "Contents" => Object::String(
                            // UTF-16BE with byte-order mark, as the PDF spec requires for /Contents.
                            std::iter::once(0xFEFF)
                                .chain(text.encode_utf16())
                                .flat_map(u16::to_be_bytes)
                                .collect(),
                            StringFormat::Hexadecimal,
                        ),
                        "Name" => "Note",
                        "C" => vec![Object::from(1.0), Object::from(0.82), Object::from(0.0)],
                    },
                    lines,
                    Dictionary::new(),
                )
            }
        };
        // The appearance is positioned by its /Rect, so the stream content is written in page
        // coordinates and shifted into the rectangle's own origin by the leading `cm`.
        let appearance = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Form",
                "BBox" => vec![real(0.0), real(0.0), real(rect.width()), real(rect.height())],
                "Resources" => resources,
            },
            format!(
                "1 0 0 1 {} {} cm\n{content}",
                number(-rect.x0),
                number(-rect.y0)
            )
            .into_bytes(),
        );
        dict.set(b"Type", Object::Name(b"Annot".to_vec()));
        dict.set(
            b"Rect",
            Object::Array(
                [rect.x0, rect.y0, rect.x1, rect.y1]
                    .iter()
                    .map(|value| real(*value))
                    .collect(),
            ),
        );
        dict.set(b"F", Object::Integer(4));
        dict.set(
            b"AP",
            dictionary! { "N" => Object::Reference(document.add_object(appearance)) },
        );
        Some(Object::Dictionary(dict))
    }
}

/// Clamp a normalized coordinate to the page, treating NaN and infinities as the top edge.
fn clean(value: f32) -> f64 {
    if value.is_finite() {
        f64::from(value.clamp(0.0, 1.0))
    } else {
        0.0
    }
}

fn number(value: f64) -> String {
    format!("{value:.2}")
}

/// Windows and macOS tolerate differently cased paths, so the comparison does too.
fn is_same_path(source: &Path, destination: &Path) -> bool {
    source.to_string_lossy().to_lowercase() == destination.to_string_lossy().to_lowercase()
}

/// Resolve `destination` like its existing neighbours are, even when it does not exist yet.
fn canonical_destination(destination: &Path) -> anyhow::Result<PathBuf> {
    Ok(match std::fs::canonicalize(destination) {
        Ok(path) => path,
        Err(_) => std::fs::canonicalize(
            destination
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?
        .join(
            destination
                .file_name()
                .ok_or_else(|| anyhow!("{} is not a file name", destination.display()))?,
        ),
    })
}

/// Save through a sibling temporary file so a failed save never leaves a half-written PDF.
fn write_atomically(
    destination: &Path,
    write: impl FnOnce(&mut BufWriter<std::fs::File>) -> std::io::Result<()>,
) -> anyhow::Result<()> {
    let mut temporary = destination.to_path_buf();
    let name = temporary.file_name().unwrap_or_default().to_string_lossy();
    temporary.set_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let mut writer = BufWriter::new(file);
    let result = write(&mut writer)
        .and_then(|()| writer.flush())
        .and_then(|()| writer.get_ref().sync_all());
    drop(writer);
    result
        .and_then(|()| std::fs::rename(&temporary, destination))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("mdpeek-pdf-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A 200x100 page filled red, with an optional crop box, rotation and annotations.
    fn write_pdf(path: &Path, crop: Option<[i32; 4]>, rotate: i32, annots: Vec<Object>) {
        let mut doc = lopdf::Document::with_version("1.5");
        let pages_id = doc.add_object(dictionary! { "Type" => "Pages" });
        let content_id = doc.add_object(Stream::new(
            Dictionary::new(),
            b"1 0 0 rg 0 0 200 100 re f".to_vec(),
        ));
        let integers = |values: [i32; 4]| -> Object {
            Object::Array(
                values
                    .iter()
                    .map(|value| Object::Integer(i64::from(*value)))
                    .collect(),
            )
        };
        let mut page = dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => integers([0, 0, 200, 100]),
            "Contents" => content_id,
        };
        if let Some(crop) = crop {
            page.set(b"CropBox", integers(crop));
        }
        if rotate != 0 {
            page.set(b"Rotate", Object::Integer(i64::from(rotate)));
        }
        if !annots.is_empty() {
            page.set(b"Annots", Object::Array(annots));
        }
        let page_id = doc.add_object(page);
        let pages = doc.get_dictionary_mut(pages_id).unwrap();
        pages.set(b"Kids", Object::Array(vec![Object::Reference(page_id)]));
        pages.set(b"Count", Object::Integer(1));
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set(b"Root", Object::Reference(catalog));
        doc.save(path).unwrap();
    }

    fn saved_document(path: &Path) -> (lopdf::Document, Vec<Dictionary>) {
        let saved = lopdf::Document::load_mem(&std::fs::read(path).unwrap()).unwrap();
        let page = *saved.get_pages().values().next().unwrap();
        let annots = saved.get_page_annotations(page).unwrap();
        let annots = annots.iter().map(|annot| (*annot).clone()).collect();
        (saved, annots)
    }

    fn save_ink(document: &PdfDocument, path: &Path, points: &[(f32, f32)]) -> Vec<f32> {
        document
            .save_copy(
                path,
                &BTreeMap::from([(0, vec![Annotation::Ink(points.to_vec())])]),
            )
            .unwrap();
        let (_, annots) = saved_document(path);
        let values = |annot: &Dictionary, key: &[u8]| -> Vec<f32> {
            annot.get(key).unwrap().as_array().unwrap()[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_float().unwrap())
                .collect()
        };
        values(&annots[annots.len() - 1], b"InkList")
    }

    #[test]
    fn opens_and_renders_a_page() {
        let dir = scratch("render");
        let path = dir.join("page.pdf");
        write_pdf(&path, None, 0, vec![]);
        let document = PdfDocument::open(&path).unwrap();
        assert_eq!(document.page_count(), 1);
        let page = document.render_page(0, 400).unwrap();
        assert_eq!((page.width, page.height), (400, 200));
        assert_eq!(page.bgra.len(), 400 * 200 * 4);
        assert_eq!(&page.bgra[..4], &[0, 0, 255, 255]);
        let zoomed = document.render_page(0, 1600).unwrap();
        assert_eq!((zoomed.width, zoomed.height), (1600, 800));
        assert!(document.render_page(1, 400).is_err());

        std::fs::write(dir.join("empty.pdf"), b"").unwrap();
        std::fs::write(dir.join("damaged.pdf"), b"%PDF-1.4 nonsense").unwrap();
        std::fs::write(dir.join("notes.txt"), b"hello").unwrap();
        for name in ["missing.pdf", "empty.pdf", "damaged.pdf", "notes.txt"] {
            assert!(PdfDocument::open(&dir.join(name)).is_err(), "{name}");
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn large_pages_keep_a_bounded_bitmap() {
        let dir = scratch("large-page");
        let path = dir.join("page.pdf");
        write_pdf(&path, None, 0, vec![]);
        let mut document = lopdf::Document::load(&path).unwrap();
        let id = document.get_pages()[&1];
        document.get_dictionary_mut(id).unwrap().set(
            b"MediaBox",
            Object::Array(vec![0.into(), 0.into(), 10_000.into(), 10_000.into()]),
        );
        document.save(&path).unwrap();
        let page = PdfDocument::open(&path)
            .unwrap()
            .render_page(0, 10000)
            .unwrap();
        assert!(u32::from(page.width) * u32::from(page.height) <= 6_010_000);
        assert_eq!(
            page.bgra.len(),
            usize::from(page.width) * usize::from(page.height) * 4
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn save_copy_adds_annotations_and_keeps_existing_content() {
        let dir = scratch("annotations");
        let source = dir.join("source.pdf");
        write_pdf(
            &source,
            None,
            0,
            vec![Object::Dictionary(
                dictionary! { "Type" => "Annot", "Subtype" => "Square" },
            )],
        );
        let original = std::fs::read(&source).unwrap();
        let document = PdfDocument::open(&source).unwrap();
        let annotations = BTreeMap::from([(
            0,
            vec![
                Annotation::Ink(vec![(0.1, 0.2), (0.3, 0.4)]),
                Annotation::Highlight {
                    start: (0.2, 0.5),
                    end: (0.6, 0.52),
                },
                Annotation::Note {
                    at: (0.8, 0.2),
                    text: "Review this (café)".into(),
                },
                Annotation::Ink(vec![]),
            ],
        )]);
        let copy = dir.join("copy.pdf");
        document.save_copy(&copy, &annotations).unwrap();

        let (saved, annots) = saved_document(&copy);
        let subtypes: Vec<String> = annots
            .iter()
            .map(|annot| {
                String::from_utf8_lossy(annot.get(b"Subtype").unwrap().as_name().unwrap())
                    .into_owned()
            })
            .collect();
        assert_eq!(subtypes, ["Square", "Ink", "Highlight", "Text"]);
        assert!(
            saved
                .get_page_content(*saved.get_pages().values().next().unwrap())
                .windows(4)
                .any(|window| window == b"re f")
        );
        let quads: Vec<f32> = annots[2]
            .get(b"QuadPoints")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|value| (value.as_float().unwrap() * 100.0).round())
            .collect();
        assert_eq!(
            quads,
            [
                4000.0, 5000.0, 12000.0, 5000.0, 4000.0, 4800.0, 12000.0, 4800.0
            ]
        );
        let text: Vec<u16> = annots[3]
            .get(b"Contents")
            .unwrap()
            .as_str()
            .unwrap()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_be_bytes(*pair))
            .collect();
        assert_eq!(
            String::from_utf16(&text[1..]).unwrap(),
            "Review this (café)"
        );
        for (index, annot) in annots.iter().enumerate() {
            if index == 0 {
                continue;
            }
            annot
                .get(b"AP")
                .unwrap()
                .as_dict()
                .unwrap()
                .get(b"N")
                .unwrap()
                .as_reference()
                .unwrap();
        }

        let reopened = PdfDocument::open(&copy).unwrap();
        reopened.render_page(0, 400).unwrap();
        assert_eq!(reopened.page_notes(0), ["Review this (café)"]);
        assert!(document.save_copy(&source, &annotations).is_err());
        let alias = dir.join("hardlink.pdf");
        std::fs::hard_link(&source, &alias).unwrap();
        assert!(document.save_copy(&alias, &annotations).is_err());
        if cfg!(windows) {
            assert!(
                document
                    .save_copy(&dir.join(".").join("SOURCE.pdf"), &annotations)
                    .is_err()
            );
        }
        assert!(
            document
                .save_copy(&dir.join("short.pdf"), &BTreeMap::from([(7, vec![])]))
                .is_err()
        );
        assert!(!dir.join("short.pdf").exists());
        assert_eq!(std::fs::read(&source).unwrap(), original);

        document.save_copy(&copy, &BTreeMap::new()).unwrap();
        assert_eq!(saved_document(&copy).1.len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn coordinates_follow_crop_and_rotation() {
        let dir = scratch("geometry");
        let path = dir.join("page.pdf");
        let copy = dir.join("copy.pdf");
        let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
        for (crop, rotate, expected) in [
            (
                Some([50, 25, 150, 75]),
                0,
                [50.0, 75.0, 150.0, 75.0, 150.0, 25.0],
            ),
            (
                Some([50, 25, 150, 75]),
                90,
                [50.0, 25.0, 50.0, 75.0, 150.0, 75.0],
            ),
            (None, 180, [200.0, 0.0, 0.0, 0.0, 0.0, 100.0]),
            (None, 270, [200.0, 100.0, 200.0, 0.0, 0.0, 0.0]),
        ] {
            write_pdf(&path, crop, rotate, vec![]);
            let document = PdfDocument::open(&path).unwrap();
            assert_eq!(
                save_ink(&document, &copy, &corners),
                expected,
                "rotate {rotate}"
            );
            if rotate == 90 {
                let page = document.render_page(0, 100).unwrap();
                assert_eq!((page.width, page.height), (100, 200));
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}

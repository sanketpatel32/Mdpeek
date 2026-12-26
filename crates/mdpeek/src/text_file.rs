use std::{borrow::Cow, io::Read as _, path::Path};

use anyhow::{Result, ensure};

pub const MAX_TEXT_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Encoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextFormat {
    encoding: Encoding,
    crlf: bool,
    mixed: bool,
}

impl TextFormat {
    pub fn label(self) -> &'static str {
        match self.encoding {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
        }
    }

    pub fn line_ending(self) -> &'static str {
        if self.mixed {
            "Mixed"
        } else if self.crlf {
            "CRLF"
        } else {
            "LF"
        }
    }

    fn decode(bytes: Vec<u8>) -> Result<(String, Self)> {
        use Encoding::*;
        let (mut text, encoding) = match bytes.as_slice() {
            [0xff, 0xfe, 0, 0, ..] | [0, 0, 0xfe, 0xff, ..] => {
                anyhow::bail!("UTF-32 is unsupported")
            }
            [0xff, 0xfe, ..] | [0xfe, 0xff, ..] => {
                ensure!(bytes.len().is_multiple_of(2), "Truncated UTF-16 code unit");
                let le = bytes[0] == 0xff;
                let units = bytes[2..].as_chunks::<2>().0.iter().map(|&b| {
                    if le {
                        u16::from_le_bytes(b)
                    } else {
                        u16::from_be_bytes(b)
                    }
                });
                (
                    char::decode_utf16(units).collect::<Result<String, _>>()?,
                    if le { Utf16Le } else { Utf16Be },
                )
            }
            [0xef, 0xbb, 0xbf, rest @ ..] => (std::str::from_utf8(rest)?.to_owned(), Utf8Bom),
            _ => (String::from_utf8(bytes)?, Utf8),
        };
        ensure!(
            !text.contains('\0'),
            "Binary data or missing UTF-16 byte order mark"
        );
        // Normalize uniform Windows files for editing. Mixed endings stay untouched.
        let has_crlf = text.contains("\r\n");
        let crlf = has_crlf
            && text
                .split_inclusive('\n')
                .all(|line| !line.ends_with('\n') || line.ends_with("\r\n"));
        if crlf {
            text = text.replace("\r\n", "\n");
        }
        Ok((
            text,
            Self {
                encoding,
                crlf,
                mixed: has_crlf && !crlf,
            },
        ))
    }

    pub fn encode(self, text: &str) -> Cow<'_, [u8]> {
        use Encoding::*;
        if self.encoding == Utf8 && !self.crlf {
            return Cow::Borrowed(text.as_bytes());
        }
        let normalized;
        let text = if self.crlf {
            normalized = text.replace("\r\n", "\n").replace('\n', "\r\n");
            &normalized
        } else {
            text
        };
        let mut bytes = Vec::with_capacity(text.len() + 3);
        match self.encoding {
            Utf8 | Utf8Bom => {
                if self.encoding == Utf8Bom {
                    bytes.extend_from_slice(b"\xef\xbb\xbf");
                }
                bytes.extend_from_slice(text.as_bytes());
            }
            Utf16Le | Utf16Be => {
                for unit in std::iter::once(0xfeff).chain(text.encode_utf16()) {
                    bytes.extend(if self.encoding == Utf16Le {
                        unit.to_le_bytes()
                    } else {
                        unit.to_be_bytes()
                    });
                }
            }
        }
        Cow::Owned(bytes)
    }
}

pub(crate) fn convert(text: &str, encoding: &str, ending: &str) -> Result<Vec<u8>> {
    let encoding = match encoding {
        "UTF-8" => Encoding::Utf8,
        "UTF-8 BOM" => Encoding::Utf8Bom,
        "UTF-16 LE" => Encoding::Utf16Le,
        "UTF-16 BE" => Encoding::Utf16Be,
        _ => anyhow::bail!("Unknown text encoding"),
    };
    ensure!(matches!(ending, "LF" | "CRLF"), "Unknown line ending");
    let format = TextFormat {
        encoding,
        crlf: ending == "CRLF",
        mixed: false,
    };
    let value = text.replace("\r\n", "\n").replace('\r', "\n");
    let bytes = format.encode(&value).into_owned();
    ensure!(
        bytes.len() <= MAX_TEXT_BYTES as usize,
        "Encoded copy exceeds the editing limit"
    );
    Ok(bytes)
}

pub fn read_text(path: &Path) -> Result<(String, TextFormat)> {
    let file = std::fs::File::open(path)?;
    ensure!(
        file.metadata()?.len() <= MAX_TEXT_BYTES,
        "File exceeds the 32 MiB editing limit"
    );
    let mut bytes = Vec::new();
    file.take(MAX_TEXT_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_TEXT_BYTES,
        "File exceeds the 32 MiB editing limit"
    );
    TextFormat::decode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_normalizes_mixed_endings_and_preserves_unicode() {
        for encoding in ["UTF-8", "UTF-8 BOM", "UTF-16 LE", "UTF-16 BE"] {
            for ending in ["LF", "CRLF"] {
                let (text, format) =
                    TextFormat::decode(convert("a\r\nb\n茶\r", encoding, ending).unwrap()).unwrap();
                assert_eq!(format.label(), encoding);
                assert_eq!(format.line_ending(), ending);
                assert_eq!(text, "a\nb\n茶\n");
            }
        }
        assert!(convert("a", "unknown", "LF").is_err());
    }

    #[test]
    fn preserves_unicode_bom_and_line_endings() {
        for encoding in [
            Encoding::Utf8,
            Encoding::Utf8Bom,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
        ] {
            for crlf in [false, true] {
                let format = TextFormat {
                    encoding,
                    crlf,
                    mixed: false,
                };
                let sample = "日本語 · café 📝\nsecond line\n";
                let bytes = format.encode(sample).into_owned();
                let (text, detected) = TextFormat::decode(bytes.clone()).unwrap();
                assert_eq!(text, sample);
                assert_eq!(detected, format);
                assert_eq!(detected.encode(&text).as_ref(), bytes);
            }
        }
        let mixed = b"a\r\nb\nc";
        let (text, format) = TextFormat::decode(mixed.to_vec()).unwrap();
        assert_eq!(format.line_ending(), "Mixed");
        assert_eq!(format.encode(&text).as_ref(), mixed);
    }

    #[test]
    fn bom_only_utf16_round_trips_and_line_ending_labels_follow_the_text() {
        for (bytes, label) in [
            (vec![0xff, 0xfe], "UTF-16 LE"),
            (vec![0xfe, 0xff], "UTF-16 BE"),
        ] {
            let (text, format) = TextFormat::decode(bytes.clone()).unwrap();
            assert_eq!(text, "");
            assert_eq!(format.label(), label);
            assert_eq!(format.encode(&text).as_ref(), bytes);
        }
        let (text, crlf) = TextFormat::decode(b"a\r\nb\r\n".to_vec()).unwrap();
        assert_eq!(text, "a\nb\n");
        assert_eq!(crlf.line_ending(), "CRLF");
        let (_, lf) = TextFormat::decode(b"a\rb".to_vec()).unwrap();
        assert_eq!(lf.line_ending(), "LF");
    }

    #[test]
    fn editable_formats_round_trip_boms_and_windows_newlines() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["file.md", "file.rs", "file.csv"] {
            let path = dir.path().join(name);
            for bytes in [b"\xef\xbb\xbfA\r\n".as_slice(), b"\xff\xfeA\0\r\0\n\0"] {
                std::fs::write(&path, bytes).unwrap();
                let (text, format) = read_text(&path).unwrap();
                assert_eq!(text, "A\n");
                assert_eq!(format.encode(&text).as_ref(), bytes);
            }
        }
    }

    #[test]
    fn read_text_decodes_utf16_plain_text_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.txt");
        let format = TextFormat {
            encoding: Encoding::Utf16Le,
            crlf: true,
            mixed: false,
        };
        std::fs::write(&path, format.encode("日本語\nsecond\n")).unwrap();
        let (text, detected) = read_text(&path).unwrap();
        assert_eq!(text, "日本語\nsecond\n");
        assert_eq!(detected, format);
    }

    #[test]
    fn invalid_text_never_becomes_replacement_characters() {
        for bytes in [
            vec![255, 254, 65],
            vec![254, 255, 216, 0],
            vec![255, 254, 0, 0],
            vec![0, 0, 254, 255],
            vec![255],
            vec![0, 65],
        ] {
            assert!(TextFormat::decode(bytes).is_err());
        }
    }
}

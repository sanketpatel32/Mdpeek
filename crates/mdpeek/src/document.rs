use std::{
    borrow::Cow,
    cell::OnceCell,
    io::Read as _,
    ops::Range,
    path::{Path, PathBuf},
    time::SystemTime,
};

use gpui_kit::component::{
    ActiveTheme as _, ElementExt as _, IconName, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    clipboard::Clipboard,
    h_flex,
    input::{Editor, EditorState, Enter, InputEvent, Position, TabSize},
    menu::{DropdownMenu as _, PopupMenuItem},
    resizable::{h_resizable, resizable_panel, v_resizable},
    scroll::ScrollableElement,
    table::{DataTable, TableState},
    text::{MarkdownExtensions, TextView, TextViewState, TextViewStyle},
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use markdown::{
    ParseOptions,
    mdast::{Node, Root},
    to_mdast,
};

use crate::{
    annotation::{AnnotationStroke, normalized_point, save_annotated_png, stroke_path},
    app::Mdpeek,
    drawing_view::DrawingView,
    editor_format::FormatOperation,
    math::{InlineMathPlugin, MathPlugin},
    mermaid::MermaidPlugin,
    pdf_view::PdfView,
    settings::{DocumentPosition, PageWidth, file_identity},
    spreadsheet::{Sheet, Workbook},
    workspace::write_file_atomically,
};

use crate::text_file::{MAX_TEXT_BYTES, TextFormat, read_text};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    Markdown,
    PlainText,
    Code,
    Json,
    Csv,
    Xlsx,
    Image,
    Excalidraw,
    Pdf,
    Unknown,
}

impl DocumentKind {
    pub fn from_path(path: &Path) -> Self {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        match extension.as_str() {
            "md" | "markdown" | "mdx" => Self::Markdown,
            "txt" | "log" | "text" => Self::PlainText,
            "csv" | "tsv" => Self::Csv,
            "xlsx" => Self::Xlsx,
            "json" | "geojson" | "webmanifest" => Self::Json,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif" => Self::Image,
            "pdf" => Self::Pdf,
            "excalidraw" => Self::Excalidraw,
            "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" | "css" | "scss" | "less" | "html"
            | "htm" | "xml" | "vue" | "svelte" | "yml" | "yaml" | "toml" | "ini" | "cfg"
            | "conf" | "env" | "sh" | "bash" | "py" | "rb" | "go" | "rs" | "java" | "c" | "h"
            | "cpp" | "cs" | "php" | "swift" | "kt" | "scala" | "sql" | "graphql" | "proto"
            | "lua" | "r" | "dart" | "diff" | "patch" => Self::Code,
            _ => Self::Unknown,
        }
    }

    pub fn is_text_editable(self) -> bool {
        !matches!(
            self,
            Self::Image | Self::Pdf | Self::Xlsx | Self::Excalidraw
        )
    }

    fn language(self, path: Option<&Path>) -> String {
        if self == Self::Markdown {
            return "markdown".to_string();
        }
        if self == Self::Json {
            return "json".to_string();
        }
        if self == Self::PlainText || self == Self::Csv {
            return "text".to_string();
        }

        match path
            .and_then(|path| path.extension())
            .and_then(|extension| extension.to_str())
            .unwrap_or_default()
        {
            "mjs" | "cjs" | "jsx" => "javascript",
            "tsx" => "tsx",
            "ts" => "typescript",
            "yml" => "yaml",
            "htm" => "html",
            "sh" => "bash",
            "rb" => "ruby",
            "cs" => "csharp",
            "cpp" | "h" | "c" => "cpp",
            extension => extension,
        }
        .to_string()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ViewMode {
    #[default]
    Preview,
    Edit,
    Split,
}

impl ViewMode {
    pub fn next_for_edit_toggle(self) -> Self {
        match self {
            Self::Preview => Self::Edit,
            Self::Edit | Self::Split => Self::Preview,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Preview => "Preview",
            Self::Edit => "Edit",
            Self::Split => "Split",
        }
    }
}

struct DocumentStats {
    words: usize,
    lines: usize,
    chars: usize,
    paragraphs: usize,
}

impl DocumentStats {
    fn count(value: &str) -> Self {
        let mut lines = 0;
        let mut paragraphs = 0;
        let mut blank = true;
        for line in value.lines() {
            lines += 1;
            let empty = line.trim().is_empty();
            if blank && !empty {
                paragraphs += 1;
            }
            blank = empty;
        }
        Self {
            words: value.split_whitespace().count(),
            lines,
            chars: value.chars().count(),
            paragraphs,
        }
    }
}

pub struct OutlineEntry {
    pub level: u8,
    pub title: String,
    pub source: Range<usize>,
}

#[derive(Default)]
pub struct Outline {
    pub headings: Vec<OutlineEntry>,
    pub tasks: Vec<OutlineEntry>,
    pub completed: Vec<OutlineEntry>,
}

impl Outline {
    pub fn open_checklist(&self) -> String {
        self.tasks
            .iter()
            .map(|task| format!("- [ ] {}", task.title))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// Keep the sidebar cheap even when the document is a generated log or API response.
const OUTLINE_LIMIT: usize = 150;

fn text_outline(text: &str) -> Outline {
    let mut outline = Outline::default();
    let mut start = 0;
    let mut blank = true;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if blank && !trimmed.is_empty() {
            outline.headings.push(OutlineEntry {
                level: 1,
                title: trimmed.chars().take(80).collect(),
                source: start..start + line.len(),
            });
            if outline.headings.len() == OUTLINE_LIMIT {
                break;
            }
        }
        blank = trimmed.is_empty();
        start += line.len();
    }
    outline
}

fn json_outline(text: &str) -> Outline {
    // Walk strings, not a deserialized map. Repeated keys need distinct byte offsets.
    let mut outline = Outline::default();
    let mut depth = 0usize;
    let mut start: Option<usize> = None;
    let mut escaped = false;
    for (i, byte) in text.bytes().enumerate() {
        if let Some(open) = start {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                start = None;
                if depth <= 4 && text[i + 1..].trim_start().starts_with(':') {
                    let raw = &text[open..=i];
                    let title = if raw.len() <= 256 {
                        serde_json::from_str::<String>(raw).unwrap_or_else(|_| raw.to_owned())
                    } else {
                        raw.chars().take(80).collect()
                    };
                    outline.headings.push(OutlineEntry {
                        level: depth.max(1) as u8,
                        title: if title.trim().is_empty() {
                            "\"\"".into()
                        } else {
                            title.escape_debug().to_string()
                        },
                        source: open..i + 1,
                    });
                    if outline.headings.len() == OUTLINE_LIMIT {
                        break;
                    }
                }
            }
        } else {
            match byte {
                b'"' => start = Some(i),
                b'{' | b'[' => depth = depth.saturating_add(1),
                b'}' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    outline
}

pub(crate) struct MarkdownTask {
    pub text: String,
    pub line: usize,
    pub source: Range<usize>,
}

fn visit_tasks(node: &Node, include_completed: bool, visit: &mut impl FnMut(bool, MarkdownTask)) {
    if let Node::ListItem(item) = node
        && let Some(checked) = item.checked
        && (!checked || include_completed)
        && let Some(first) = item.children.first()
        && let Some(position) = first.position()
    {
        let text = first
            .to_string()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        visit(
            checked,
            MarkdownTask {
                text: if text.is_empty() {
                    "Untitled task".into()
                } else {
                    text
                },
                line: position.start.line,
                source: position.start.offset..position.end.offset,
            },
        );
    }
    if let Some(children) = node.children() {
        for child in children {
            visit_tasks(child, include_completed, visit);
        }
    }
}

pub(crate) fn parse_markdown_root(source: &str) -> Option<Root> {
    let mut options = ParseOptions::gfm();
    options.constructs.frontmatter = true;
    let Ok(Node::Root(root)) = to_mdast(source, &options) else {
        return None;
    };
    Some(root)
}

pub(crate) fn open_markdown_tasks(source: &str) -> Vec<MarkdownTask> {
    let mut tasks = Vec::new();
    if let Some(root) = parse_markdown_root(source) {
        visit_tasks(&Node::Root(root), false, &mut |_, task| tasks.push(task));
    }
    tasks
}

fn markdown_outline(kind: DocumentKind, source: &str) -> Outline {
    if kind != DocumentKind::Markdown {
        return Outline::default();
    }
    let Some(root) = parse_markdown_root(source) else {
        return Outline::default();
    };
    let mut tasks = Vec::new();
    let mut completed = Vec::new();
    for child in &root.children {
        visit_tasks(child, true, &mut |checked, task| {
            let entries = if checked { &mut completed } else { &mut tasks };
            entries.push(OutlineEntry {
                level: 1,
                title: task.text,
                source: task.source,
            });
        });
    }
    let headings = root
        .children
        .into_iter()
        .filter_map(|node| {
            let Node::Heading(heading) = &node else {
                return None;
            };
            let position = heading.position.as_ref()?;
            let title = node
                .to_string()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            (!title.is_empty()).then_some(OutlineEntry {
                level: heading.depth,
                title,
                source: position.start.offset..position.end.offset,
            })
        })
        .collect();
    Outline {
        headings,
        tasks,
        completed,
    }
}

pub struct DocumentView {
    pub path: Option<PathBuf>,
    pub kind: DocumentKind,
    editor: Entity<EditorState>,
    preview: Entity<TextViewState>,
    outline: OnceCell<Outline>,
    pub show_completed: bool,
    stats: OnceCell<DocumentStats>,
    mode: ViewMode,
    saved_value: String,
    pub text_format: TextFormat,
    dirty: bool,
    pdf: Option<Entity<PdfView>>,
    pub drawing: Option<Entity<DrawingView>>,
    workbook: Option<Workbook>,
    selected_sheet: usize,
    sheet: Option<Result<Entity<TableState<Sheet>>, String>>,
    modified_at: Option<SystemTime>,
    zoom: f32,
    page_width: PageWidth,
    typewriter_enabled: bool,
    typewriter_center_pending: bool,
    position_restore_pending: Option<DocumentPosition>,
    version_history_setting: bool,
    annotation_enabled: bool,
    annotation_color_index: usize,
    annotation_size: f32,
    annotation_strokes: Vec<AnnotationStroke>,
    current_annotation: Option<AnnotationStroke>,
    annotation_bounds: Option<Bounds<Pixels>>,
    owner: Option<WeakEntity<Mdpeek>>,
    _subscriptions: Vec<Subscription>,
}

impl DocumentView {
    pub fn new(
        path: Option<PathBuf>,
        source: DocumentSource,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let DocumentSource {
            kind,
            text: content,
            text_format,
            workbook,
        } = source;
        let language = kind.language(path.as_deref());
        let editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language(language)
                .line_number(true)
                .indent_guides(kind != DocumentKind::Markdown)
                .folding(kind != DocumentKind::Markdown)
                .tab_size(TabSize {
                    tab_size: 2,
                    ..Default::default()
                })
                .searchable(true)
                .placeholder(if kind == DocumentKind::Markdown {
                    "Start writing or type / to insert a block"
                } else {
                    ""
                })
                .default_value(content.clone());
            if kind == DocumentKind::Markdown {
                state.lsp_mut().completion_provider =
                    Some(crate::completion::MarkdownCompletions::provider());
            }
            state
        });
        let preview_source = renderable_source(kind, &content);
        let preview = cx.new(|cx| TextViewState::markdown(preview_source.as_ref(), cx));
        let mut subscriptions = vec![cx.subscribe(&editor, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let value = this.editor.read(cx).value();
                this.dirty = value.as_ref() != this.saved_value;
                this.refresh_preview(&value, cx);
                if this.typewriter_enabled {
                    this.typewriter_center_pending = true;
                }
                cx.notify();
            }
        })];
        let drawing = path
            .as_ref()
            .filter(|_| kind == DocumentKind::Excalidraw)
            .map(|path| cx.new(|cx| DrawingView::new(path.clone(), cx)));
        let pdf = path
            .as_ref()
            .filter(|_| kind == DocumentKind::Pdf)
            .map(|path| cx.new(|cx| PdfView::new(path.clone(), cx)));
        if let Some(pdf) = &pdf {
            subscriptions.push(cx.observe(pdf, |this, pdf, cx| {
                let dirty = pdf.read(cx).is_dirty();
                if this.dirty != dirty {
                    this.dirty = dirty;
                    cx.notify();
                }
            }));
        }

        let (workbook, sheet) = match workbook {
            Some((workbook, sheet)) => (Some(workbook), Some(Ok(sheet))),
            None if kind == DocumentKind::Csv => (None, Some(csv_sheet(path.as_deref(), &content))),
            None => (None, None),
        };
        let sheet = sheet.map(|sheet| {
            sheet
                .map(|sheet| cx.new(|cx| TableState::new(sheet, window, cx).col_movable(false)))
                .map_err(|error| error.to_string())
        });

        Self {
            path: path.clone(),
            kind,
            editor,
            preview,
            mode: match kind {
                DocumentKind::Markdown => ViewMode::Preview,
                DocumentKind::Csv
                | DocumentKind::Xlsx
                | DocumentKind::Image
                | DocumentKind::Excalidraw
                | DocumentKind::Pdf => ViewMode::Preview,
                _ => ViewMode::Edit,
            },
            outline: OnceCell::new(),
            show_completed: false,
            stats: OnceCell::new(),
            saved_value: content,
            text_format,
            dirty: false,
            pdf,
            drawing,
            workbook,
            selected_sheet: 0,
            sheet,
            modified_at: path
                .as_ref()
                .and_then(|path| std::fs::metadata(path).ok())
                .and_then(|metadata| metadata.modified().ok()),
            zoom: 1.0,
            page_width: PageWidth::default(),
            typewriter_enabled: false,
            typewriter_center_pending: false,
            position_restore_pending: None,
            version_history_setting: false,
            annotation_enabled: false,
            annotation_color_index: 0,
            annotation_size: 4.0,
            annotation_strokes: Vec::new(),
            current_annotation: None,
            annotation_bounds: None,
            owner: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn untitled_with(
        kind: DocumentKind,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new(
            None,
            DocumentSource {
                kind,
                text,
                text_format: TextFormat::default(),
                workbook: None,
            },
            window,
            cx,
        )
    }

    pub fn title(&self) -> SharedString {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or(match self.kind {
                DocumentKind::PlainText => "Untitled.txt",
                DocumentKind::Json => "Untitled.json",
                _ => "Untitled",
            })
            .to_string()
            .into()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn pdf(&self) -> Option<Entity<PdfView>> {
        self.pdf.clone()
    }

    pub fn value(&self, cx: &App) -> String {
        self.editor.read(cx).value().to_string()
    }

    pub fn toggle_edit(&mut self, cx: &mut Context<Self>) {
        self.set_mode(self.mode.next_for_edit_toggle(), cx);
    }

    pub fn mode(&self) -> ViewMode {
        self.mode
    }

    pub fn editor_focus(&self, cx: &App) -> Option<FocusHandle> {
        if let Some(pdf) = &self.pdf {
            return Some(pdf.read(cx).focus());
        }
        if self.kind == DocumentKind::Xlsx
            || (self.kind == DocumentKind::Csv && self.is_preview_only())
        {
            return self
                .sheet
                .as_ref()?
                .as_ref()
                .ok()
                .map(|sheet| sheet.focus_handle(cx));
        }
        (self.kind.is_text_editable() && self.mode != ViewMode::Preview)
            .then(|| self.editor.focus_handle(cx))
    }

    pub fn externally_changed(&self) -> bool {
        // The active drawing watches the file itself, including atomic replacements.
        if self.drawing.is_some() {
            return false;
        }
        let Some(path) = &self.path else {
            return false;
        };
        let Ok(modified) = std::fs::metadata(path).and_then(|metadata| metadata.modified()) else {
            return false;
        };
        self.modified_at.is_none_or(|known| modified != known)
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn change_zoom(&mut self, delta: Option<f32>, cx: &mut Context<Self>) {
        if let Some(drawing) = &self.drawing {
            drawing.update(cx, |drawing, cx| drawing.zoom(delta, cx));
            return;
        }
        if let Some(pdf) = &self.pdf {
            pdf.update(cx, |pdf, cx| pdf.change_zoom(delta, cx));
            return;
        }
        let max = if matches!(self.kind, DocumentKind::Csv | DocumentKind::Xlsx) {
            2.
        } else {
            4.
        };
        self.zoom = delta.map_or(1., |delta| (self.zoom + delta).clamp(0.5, max));
        if let Some(Ok(sheet)) = &self.sheet {
            sheet.update(cx, |sheet, cx| {
                sheet.delegate_mut().zoom = self.zoom;
                cx.notify();
            });
        }
        cx.notify();
    }

    pub fn outline(&self, cx: &App) -> &Outline {
        self.outline.get_or_init(|| {
            let source = self.editor.read(cx).value();
            match self.kind {
                DocumentKind::PlainText => text_outline(&source),
                DocumentKind::Json => json_outline(&source),
                _ => markdown_outline(self.kind, &source),
            }
        })
    }

    pub fn reveal_heading(
        &mut self,
        source_range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.mode != ViewMode::Edit {
            let source = self.value(cx);
            if let (Some(prefix), Some(heading)) = (
                source.get(..source_range.start),
                source.get(source_range.clone()),
            ) {
                let rendered_len = |text: &str| {
                    if self.kind == DocumentKind::Markdown {
                        expand_wiki_links(text).len()
                    } else {
                        text.len()
                    }
                };
                let start = rendered_len(prefix);
                let end = start + rendered_len(heading);
                self.preview.update(cx, |preview, cx| {
                    let rendered = preview.rendered_text();
                    if let Some(range) = rendered.range_for_source(start..end) {
                        _ = preview.reveal_range(range, cx);
                    }
                });
            }
        }
        if self.mode != ViewMode::Preview {
            self.reveal_offset(source_range.start, window, cx);
        }
    }

    fn refresh_preview(&mut self, value: &str, cx: &mut Context<Self>) {
        self.outline.take();
        self.stats.take();
        if self.kind != DocumentKind::Markdown {
            return;
        }
        let preview_source = renderable_source(self.kind, value);
        self.preview
            .update(cx, |preview, cx| preview.set_text(&preview_source, cx));
    }

    pub fn reveal_offset(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.kind == DocumentKind::Csv && self.is_preview_only() {
            self.toggle_csv_source(window, cx);
        } else if self.mode == ViewMode::Preview {
            self.set_mode(ViewMode::Edit, cx);
        }
        self.editor.update(cx, |editor, cx| {
            let value = editor.value();
            let offset = value.floor_char_boundary(offset);
            let mut line = 0u32;
            let mut character = 0u32;
            for ch in value[..offset].chars() {
                if ch == '\n' {
                    line += 1;
                    character = 0;
                } else {
                    character += ch.len_utf16() as u32;
                }
            }
            editor.set_cursor_position(Position { line, character }, window, cx);
        });
    }

    pub fn select_offset(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            let offset = offset.min(editor.value().len());
            editor.set_selected_range(offset..offset, cx);
        });
    }

    pub fn reading_position(&self, cx: &App) -> DocumentPosition {
        let editor = self.editor.read(cx);
        let preview_top = self.preview.read(cx).list_state().logical_scroll_top();
        DocumentPosition {
            mode: self.mode,
            cursor: editor.selected_range().start,
            editor_scroll_y: editor.scroll_y_f64(),
            preview_item: preview_top.item_ix,
            preview_offset_in_item: f32::from(preview_top.offset_in_item),
        }
    }

    pub fn restore_position(&mut self, position: DocumentPosition, cx: &mut Context<Self>) {
        self.set_mode(position.mode, cx);
        self.select_offset(position.cursor, cx);
        self.position_restore_pending = Some(position);
        cx.notify();
    }

    fn apply_position_restore(
        &mut self,
        position: DocumentPosition,
        attempt: u8,
        cx: &mut Context<Self>,
    ) {
        if attempt == 0 {
            self.editor.update(cx, |editor, cx| {
                editor.set_scroll_y_f64(position.editor_scroll_y, cx);
            });
        }
        if self.kind != DocumentKind::Markdown {
            return;
        }
        let preview = self.preview.read(cx);
        let ready =
            !preview.rendered_text().source().is_empty() && preview.list_state().item_count() > 0;
        if !ready {
            if attempt < 60 {
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(50))
                        .await;
                    _ = this.update(cx, |view, cx| {
                        view.apply_position_restore(position, attempt + 1, cx);
                    });
                })
                .detach();
            }
            return;
        }
        preview.list_state().scroll_to(ListOffset {
            item_ix: position.preview_item,
            offset_in_item: px(position.preview_offset_in_item),
        });
        cx.notify();
    }

    pub fn toggle_task(
        &mut self,
        checked: bool,
        marker_range: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = self.editor.read(cx).value();
        let Some(range) = task_marker_range(value.as_ref(), marker_range) else {
            return;
        };
        self.replace_range(
            range,
            if checked { "[x]" } else { "[ ]" }.to_string(),
            window,
            cx,
        );
    }

    pub fn table_at_cursor(&self, cx: &App) -> Option<crate::table::MarkdownTable> {
        if self.kind != DocumentKind::Markdown {
            return None;
        }
        self.editor.read_with(cx, |editor, _| {
            crate::table::parse_table_at(editor.value().as_ref(), editor.selected_range().start)
        })
    }

    pub fn replace_range(
        &mut self,
        range: std::ops::Range<usize>,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor.update(cx, |editor, cx| {
            editor.set_selected_range(range, cx);
            editor.replace(text, window, cx);
        });
        self.dirty = self.editor.read(cx).value().as_ref() != self.saved_value;
        cx.notify();
    }

    fn center_typewriter_cursor(&mut self, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            let Some((caret, _)) = editor.cursor_layout() else {
                return;
            };
            let input_bounds = editor.input_bounds();
            let viewport_height = f32::from(input_bounds.size.height);
            if viewport_height <= 0. {
                return;
            }
            let content_center = f32::from(caret.origin.y - input_bounds.origin.y)
                + f32::from(caret.size.height) / 2.;
            let desired_scroll = viewport_height / 2. - content_center;
            if (desired_scroll as f64 - editor.scroll_y_f64()).abs() > 1. {
                editor.set_scroll_y_f64(f64::from(desired_scroll), cx);
            }
        });
    }

    pub fn apply_editor_settings(
        &mut self,
        settings: &crate::settings::AppSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typewriter_enabled = settings.typewriter_mode && self.kind.is_text_editable();
        let was_enabled = self.typewriter_enabled;
        self.typewriter_enabled = typewriter_enabled;
        self.version_history_setting = settings.version_history;
        self.page_width = settings.page_width;
        self.editor.update(cx, |editor, cx| {
            editor.set_line_number(settings.editor_line_numbers, window, cx);
            if self.kind == DocumentKind::Markdown {
                editor.set_folding(settings.editor_line_numbers, window, cx);
                editor.set_indent_guides(settings.editor_line_numbers, window, cx);
            }
            editor.set_soft_wrap(settings.editor_word_wrap, window, cx);
        });
        if typewriter_enabled && !was_enabled {
            self.center_typewriter_cursor(cx);
        }
    }

    pub fn selected_range(&self, cx: &App) -> std::ops::Range<usize> {
        self.editor.read(cx).selected_range()
    }

    pub fn apply_edit_result(
        &mut self,
        result: crate::editor_ops::EditResult,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if result.text == self.editor.read(cx).value().as_ref() {
            return;
        }
        let length = result.text.len();
        self.editor.update(cx, |editor, cx| {
            let current_length = editor.value().len();
            editor.set_selected_range(0..current_length, cx);
            editor.replace(result.text, window, cx);
            editor.set_selected_range(result.start.min(length)..result.end.min(length), cx);
        });
        self.dirty = self.editor.read(cx).value().as_ref() != self.saved_value;
        cx.notify();
    }

    pub fn editor_is_focused(&self, window: &Window, cx: &App) -> bool {
        self.editor.focus_handle(cx).is_focused(window)
    }

    pub fn focus_editor(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus_handle = self.editor.focus_handle(cx);
        focus_handle.focus(window, cx);
    }

    pub fn is_preview_only(&self) -> bool {
        self.mode == ViewMode::Preview
    }

    pub fn insert_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.kind.is_text_editable() {
            return;
        }
        self.editor.update(cx, |editor, cx| {
            editor.insert(text, window, cx);
        });
        self.dirty = self.editor.read(cx).value().as_ref() != self.saved_value;
        cx.notify();
    }

    pub fn set_owner(&mut self, owner: WeakEntity<Mdpeek>) {
        self.owner = Some(owner);
    }

    pub fn set_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        if self.kind == DocumentKind::Markdown && self.mode != mode {
            self.mode = mode;
            cx.notify();
        }
    }

    pub fn toggle_csv_source(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.kind != DocumentKind::Csv {
            return;
        }
        self.mode = self.mode.next_for_edit_toggle();
        if self.mode == ViewMode::Preview {
            let sheet = csv_sheet(self.path.as_deref(), &self.value(cx));
            self.set_sheet(sheet, window, cx);
        }
        cx.notify();
    }

    pub fn json_action(
        &mut self,
        action: JsonAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<&'static str> {
        anyhow::ensure!(self.kind == DocumentKind::Json, "Open a JSON file first");
        let source = self.editor.read(cx).value();
        if let Err(error) = validate_json(&source) {
            self.reveal_offset(json_error_offset(&source, &error), window, cx);
            return Err(error.into());
        }
        if action == JsonAction::Validate {
            return Ok("Valid JSON");
        }
        let formatted = rewrite_json(&source, action == JsonAction::Minify)?;
        if formatted != source.as_ref() {
            self.replace_range(0..source.len(), formatted, window, cx);
            self.reveal_offset(0, window, cx);
        }
        Ok(if action == JsonAction::Minify {
            "JSON minified"
        } else {
            "JSON formatted"
        })
    }

    fn set_sheet(&mut self, sheet: Result<Sheet>, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = Some(
            sheet
                .map(|mut sheet| {
                    sheet.zoom = self.zoom;
                    cx.new(|cx| TableState::new(sheet, window, cx).col_movable(false))
                })
                .map_err(|error| error.to_string()),
        );
    }

    fn select_sheet(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(workbook) = &mut self.workbook
            && let Some(index) = workbook
                .names
                .iter()
                .position(|candidate| candidate == name)
            && self.selected_sheet != index
        {
            let sheet = workbook.sheet(index);
            self.selected_sheet = index;
            self.set_sheet(sheet, window, cx);
            if let Some(focus) = self.editor_focus(cx) {
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
            cx.notify();
        }
    }

    pub fn save(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<()> {
        self.save_with_history(path, true, cx)
    }

    pub fn save_automatic(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<()> {
        self.save_with_history(path, false, cx)
    }

    fn save_with_history(
        &mut self,
        path: PathBuf,
        force_version: bool,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        anyhow::ensure!(self.kind.is_text_editable(), "this document uses Save copy");
        let kind = DocumentKind::from_path(&path);
        anyhow::ensure!(kind.is_text_editable(), "choose a text file extension");
        if self.path.as_ref().is_some_and(|original| {
            original == &path
                || file_identity(original) == file_identity(&path)
                || same_file::is_same_file(original, &path).unwrap_or(false)
        }) {
            check_disk_version(&path, &self.text_format.encode(&self.saved_value))?;
        }
        let value = self.value(cx);
        if self.version_history_setting && kind == DocumentKind::Markdown {
            let _ = crate::history::record_previous_version(&path, &value, force_version);
        }
        write_file_atomically(&path, self.text_format.encode(&value))?;
        if kind != self.kind {
            self.kind = kind;
            if kind != DocumentKind::Markdown {
                self.mode = ViewMode::Edit;
            }
            self.refresh_preview(&value, cx);
        }
        self.saved_value = value;
        self.dirty = false;
        self.modified_at = std::fs::metadata(&path)
            .ok()
            .and_then(|metadata| metadata.modified().ok());
        self.path = Some(path);
        cx.notify();
        Ok(())
    }

    pub fn reload_from_disk(
        &mut self,
        discard_changes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if let Some(drawing) = &self.drawing {
            drawing.update(cx, |drawing, cx| drawing.refresh(cx));
            return Ok(());
        }
        let Some(path) = self.path.clone() else {
            return Ok(());
        };
        if let Some(pdf) = &self.pdf {
            pdf.update(cx, |pdf, cx| pdf.reload(discard_changes, window, cx))?;
            self.modified_at = std::fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .ok();
            return Ok(());
        }
        if self.kind == DocumentKind::Xlsx {
            let was_focused = self
                .editor_focus(cx)
                .is_some_and(|focus| focus.is_focused(window));
            let mut workbook = Workbook::open(&path)?;
            let index = self
                .workbook
                .as_ref()
                .and_then(|old| old.names.get(self.selected_sheet))
                .and_then(|name| workbook.names.iter().position(|current| current == name))
                .unwrap_or(0);
            let sheet = workbook.sheet(index)?;
            self.workbook = Some(workbook);
            self.selected_sheet = index;
            self.set_sheet(Ok(sheet), window, cx);
            if was_focused && let Some(focus) = self.editor_focus(cx) {
                window.defer(cx, move |window, cx| focus.focus(window, cx));
            }
            self.modified_at = std::fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .ok();
            cx.notify();
            return Ok(());
        }
        let content = if self.kind.is_text_editable() {
            let (text, format) = read_text(&path)?;
            self.text_format = format;
            text
        } else {
            String::new()
        };
        self.editor.update(cx, |editor, cx| {
            editor.set_value(content.clone(), window, cx);
        });
        self.refresh_preview(&content, cx);
        if self.kind == DocumentKind::Csv && self.is_preview_only() {
            self.set_sheet(csv_sheet(Some(&path), &content), window, cx);
        }
        self.modified_at = std::fs::metadata(&path)
            .ok()
            .and_then(|metadata| metadata.modified().ok());
        self.saved_value = content;
        self.dirty = false;
        cx.notify();
        Ok(())
    }

    fn is_svg_image(&self) -> bool {
        self.path
            .as_ref()
            .and_then(|path| path.extension())
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"))
    }

    fn annotation_color(&self) -> Hsla {
        const COLORS: [Hsla; 6] = [red(), yellow(), green(), blue(), white(), black()];
        COLORS[self.annotation_color_index % COLORS.len()]
    }

    fn normalized_annotation_point(&self, position: Point<Pixels>) -> Option<(f32, f32)> {
        self.annotation_bounds
            .map(|bounds| normalized_point(position, bounds))
    }

    fn annotation_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.annotation_enabled || event.button != MouseButton::Left {
            return;
        }
        let Some(point) = self.normalized_annotation_point(event.position) else {
            return;
        };
        let width = self
            .annotation_bounds
            .map(|bounds| f32::from(bounds.size.width))
            .unwrap_or(1.0)
            .max(1.0);
        self.current_annotation = Some(AnnotationStroke::new(
            point,
            self.annotation_color().opacity(0.9),
            self.annotation_size / width,
        ));
        cx.notify();
    }

    fn annotation_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.annotation_enabled {
            return;
        }
        let Some(point) = self.normalized_annotation_point(event.position) else {
            return;
        };
        if let Some(stroke) = self.current_annotation.as_mut()
            && stroke.points.last().is_none_or(|last| {
                (last.0 - point.0).abs() > 0.001 || (last.1 - point.1).abs() > 0.001
            })
        {
            stroke.points.push(point);
            cx.notify();
        }
    }

    fn annotation_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(stroke) = self.current_annotation.take() {
            if stroke.points.len() > 1 {
                self.annotation_strokes.push(stroke);
            }
            cx.notify();
        }
    }

    fn clear_annotations(&mut self, cx: &mut Context<Self>) {
        self.annotation_strokes.clear();
        self.current_annotation = None;
        cx.notify();
    }

    fn save_annotations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else {
            return;
        };
        match save_annotated_png(&path, &self.annotation_strokes) {
            Ok(output) => window
                .push_notification(format!("Saved annotated image to {}", output.display()), cx),
            Err(error) => window.push_notification(error, cx),
        }
    }

    fn render_annotation_color_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("annotation-color")
            .w(px(18.))
            .h(px(18.))
            .rounded_full()
            .bg(self.annotation_color())
            .border_1()
            .border_color(cx.theme().border)
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.annotation_color_index = (this.annotation_color_index + 1) % 6;
                    cx.notify();
                }),
            )
    }

    pub fn apply_formatting(
        &mut self,
        operation: FormatOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = self.editor.read(cx).value().to_string();
        let range = self.editor.read(cx).selected_range();
        let result = crate::editor_format::apply_format(&value, range.start, range.end, operation);
        self.apply_edit_result(result, window, cx);
        self.focus_editor(window, cx);
    }

    fn reveal_fragment(&mut self, fragment: &str, window: &mut Window, cx: &mut Context<Self>) {
        let fragment = percent_decode(fragment);
        let source = self.editor.read(cx).value().to_string();
        let Some(heading) = crate::text_transform::markdown_headings(&source)
            .into_iter()
            .find(|heading| heading.slug == fragment)
        else {
            return;
        };
        self.reveal_heading(heading.start..heading.end, window, cx);
    }

    fn render_image_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().gap_1().items_center().flex_wrap().when(
            self.kind == DocumentKind::Image && !self.is_svg_image(),
            |this| {
                this.child(
                    Button::new("annotate")
                        .ghost()
                        .xsmall()
                        .label(if self.annotation_enabled {
                            "Annotating"
                        } else {
                            "Annotate"
                        })
                        .tooltip("Toggle freehand image annotation")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.annotation_enabled = !this.annotation_enabled;
                            this.current_annotation = None;
                            cx.notify();
                        })),
                )
                .when(self.annotation_enabled, |this| {
                    this.child(self.render_annotation_color_picker(cx))
                        .child(
                            Button::new("annotation-size")
                                .ghost()
                                .xsmall()
                                .label(format!("Brush {:.0}", self.annotation_size))
                                .tooltip("Cycle brush size")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.annotation_size = match this.annotation_size as u32 {
                                        0..=3 => 4.0,
                                        4 => 8.0,
                                        8 => 12.0,
                                        _ => 2.0,
                                    };
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("annotation-clear")
                                .ghost()
                                .xsmall()
                                .label("Clear")
                                .tooltip("Clear annotations")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_annotations(cx);
                                })),
                        )
                        .child(
                            Button::new("annotation-save")
                                .ghost()
                                .xsmall()
                                .label("Save PNG")
                                .tooltip("Save annotated copy as PNG")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.save_annotations(window, cx);
                                })),
                        )
                })
            },
        )
    }

    fn render_zoom(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom_button = |id, label, tooltip, delta, cx: &mut Context<Self>| {
            Button::new(id)
                .ghost()
                .xsmall()
                .label(label)
                .tooltip(tooltip)
                .accessibility_label(tooltip)
                .on_click(cx.listener(move |this, _, _, cx| this.change_zoom(delta, cx)))
        };
        h_flex()
            .flex_none()
            .child(zoom_button(
                "zoom-out",
                SharedString::from("−"),
                "Zoom out (Ctrl+−)",
                Some(-0.25),
                cx,
            ))
            .when(!compact, |bar| {
                bar.child(zoom_button(
                    "zoom-reset",
                    SharedString::from(format!("{:.0}%", self.zoom * 100.)),
                    "Reset zoom (Ctrl+0)",
                    None,
                    cx,
                ))
            })
            .child(zoom_button(
                "zoom-in",
                SharedString::from("+"),
                "Zoom in (Ctrl++)",
                Some(0.25),
                cx,
            ))
    }

    fn render_file_actions(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .flex_none()
            .px_2()
            .py_0p5()
            .border_b_1()
            .border_color(cx.theme().border)
            .when(self.kind == DocumentKind::Csv, |bar| {
                let label = if self.is_preview_only() {
                    "Edit source"
                } else {
                    "Show table"
                };
                bar.child(
                    Button::new("csv-source")
                        .ghost()
                        .xsmall()
                        .label(label)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.toggle_csv_source(window, cx);
                            if let Some(focus) = this.editor_focus(cx) {
                                window.defer(cx, move |window, cx| focus.focus(window, cx));
                            }
                        })),
                )
            })
            .when_some(self.workbook.as_ref(), |bar, workbook| {
                let names = workbook.names.clone();
                let selected = self.selected_sheet;
                let owner = cx.weak_entity();
                bar.child(
                    Button::new("worksheet")
                        .ghost()
                        .xsmall()
                        .child(
                            div()
                                .max_w(px(150.))
                                .truncate()
                                .child(names[selected].clone()),
                        )
                        .accessibility_label(format!("Worksheet: {}", names[selected]))
                        .dropdown_menu(move |mut menu, _, _| {
                            menu = menu.scrollable(true);
                            for (index, name) in names.iter().enumerate() {
                                let owner = owner.clone();
                                let name = name.clone();
                                menu = menu.item(
                                    PopupMenuItem::new(name.clone())
                                        .checked(index == selected)
                                        .on_click(move |_, window, cx| {
                                            _ = owner.update(cx, |this, cx| {
                                                this.select_sheet(&name, window, cx)
                                            });
                                        }),
                                );
                            }
                            menu
                        }),
                )
            })
    }

    fn content_max_width(&self) -> Option<Pixels> {
        if self.kind != DocumentKind::Markdown {
            return None;
        }
        self.page_width.max_width().map(px)
    }

    fn render_editor(&self, compact: bool, cx: &App) -> impl IntoElement {
        let background = cx.theme().background;
        let writing = matches!(self.kind, DocumentKind::Markdown | DocumentKind::PlainText);
        let editor_state = self.editor.clone();
        let font_size = match (writing, compact) {
            (false, _) => 14.,
            (true, true) => 15.,
            (true, false) => 16.,
        };
        div()
            .size_full()
            .bg(background)
            .when(writing, |view| {
                view.pt(if compact { px(16.) } else { px(32.) })
                    .px(if compact { px(12.) } else { px(24.) })
            })
            .when(!writing, |view| view.pt_3().px_1())
            .when(self.kind == DocumentKind::Markdown, |element| {
                element.capture_action(move |action: &Enter, window, cx| {
                    if crate::markdown_editing::continue_markdown_list(
                        &editor_state,
                        action,
                        window,
                        cx,
                    ) {
                        cx.stop_propagation();
                    }
                })
            })
            .child(
                Editor::new(&self.editor)
                    .h(relative(1.))
                    .when(self.kind == DocumentKind::PlainText, |editor| {
                        editor.font_family(cx.theme().font_family.clone())
                    })
                    .text_size(px(font_size * self.zoom))
                    .line_height(relative(if writing { 1.65 } else { 1.55 }))
                    .p_0()
                    .border_0()
                    .bg(background)
                    .when_some(self.content_max_width(), |editor, width| {
                        editor.max_w(width).mx_auto()
                    }),
            )
    }

    fn render_preview(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let mut table = StyleRefinement::default().bg(cx.theme().background);
        table.overflow.x = Some(Overflow::Scroll);
        let header = StyleRefinement::default()
            .bg(cx.theme().muted)
            .text_color(cx.theme().foreground)
            .font_weight(FontWeight::SEMIBOLD);
        let cells = StyleRefinement::default().font_family(cx.theme().font_family.clone());
        let markdown = self.kind == DocumentKind::Markdown;
        let reading_size = px(if compact { 16. } else { 17. } * self.zoom);
        let mut style = TextViewStyle::default()
            .table(table)
            .table_head(header)
            .table_cell(cells);
        if markdown {
            style.heading_base_font_size = reading_size;
            style = style
                .paragraph_gap(rems(0.9))
                .heading_font_size(|level, body| {
                    let scale = match level {
                        1 => 1.65,
                        2 => 1.35,
                        3 => 1.18,
                        4 => 1.08,
                        _ => 1.0,
                    };
                    body * scale
                });
        }
        div().size_full().child(
            TextView::new(&self.preview)
                .style(style)
                .image_source({
                    let base = self
                        .path
                        .as_ref()
                        .and_then(|path| path.parent().map(Path::to_path_buf))
                        .unwrap_or_else(|| PathBuf::from("."));
                    move |uri| {
                        let raw = uri.as_ref();
                        let path = image_path(raw);
                        let path = if path.is_absolute() {
                            path
                        } else {
                            base.join(path)
                        };
                        ImageSource::from(path)
                    }
                })
                .markdown_extensions(markdown_extensions(uses_mdx_extensions(
                    self.path.as_deref(),
                )))
                .plugin(MathPlugin)
                .plugin(InlineMathPlugin)
                .plugin(MermaidPlugin)
                .on_task_toggle({
                    let this = cx.weak_entity();
                    move |event, window, cx| {
                        _ = this.update(cx, |document, cx| {
                            document.toggle_task(event.checked(), event.marker_range(), window, cx);
                        });
                    }
                })
                .on_link_click({
                    let owner = self.owner.clone();
                    let document_entity = cx.weak_entity();
                    let base = self
                        .path
                        .as_ref()
                        .and_then(|path| path.parent().map(Path::to_path_buf));
                    move |url, event, window, cx| {
                        if event.is_right_click() {
                            return;
                        }
                        if let Some(encoded) = url.strip_prefix("mdpeek-wiki:") {
                            let Some(owner) = owner.clone() else { return };
                            let target = percent_decode(encoded);
                            if let Some(path) = crate::links::preview_link_path(
                                target.trim(),
                                base.as_deref(),
                                crate::links::LinkKind::Wiki,
                            ) {
                                _ = owner.update(cx, |app, cx| app.open_path(path, window, cx));
                            }
                        } else if url.starts_with("http://")
                            || url.starts_with("https://")
                            || url.starts_with("mailto:")
                        {
                            cx.open_url(url);
                        } else if let Some(fragment) = url.strip_prefix('#') {
                            _ = document_entity.update(cx, |document, cx| {
                                document.reveal_fragment(fragment, window, cx);
                            });
                        } else if let Some(path) = crate::links::preview_link_path(
                            url.as_str(),
                            base.as_deref(),
                            crate::links::LinkKind::Markdown,
                        )
                        .filter(|path| path.exists())
                            && let Some(owner) = owner.clone()
                        {
                            _ = owner.update(cx, |app, cx| app.open_path(path, window, cx));
                        }
                    }
                })
                .code_block_actions(|code_block, _, _| {
                    h_flex().child(Clipboard::new("copy").value(code_block.code()))
                })
                .table_actions(|table, _, cx| {
                    h_flex()
                        .w_full()
                        .justify_end()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(format!("{} × {}", table.rows.len(), table.headers.len())),
                        )
                        .child(
                            Clipboard::new("copy-table-markdown")
                                .value(table.markdown.clone())
                                .tooltip("Copy as Markdown"),
                        )
                        .child(
                            Clipboard::new("copy-table-csv")
                                .value(table_to_csv(&table.headers, &table.rows))
                                .tooltip("Copy as CSV"),
                        )
                        .child(
                            Clipboard::new("copy-table-tsv")
                                .value(table_to_tsv(&table.headers, &table.rows))
                                .tooltip("Copy as TSV"),
                        )
                })
                .text_size(rems(self.zoom))
                .when(markdown, |view| {
                    view.font_family(cx.theme().font_family.clone())
                        .text_size(reading_size)
                        .line_height(relative(1.65))
                })
                .w_full()
                .px(if compact { px(14.) } else { px(28.) })
                .py(if compact { px(16.) } else { px(32.) })
                .scrollable(true)
                .selectable(true)
                .bg(cx.theme().background)
                .when_some(self.content_max_width(), |view, width| {
                    view.max_w(width).mx_auto()
                }),
        )
    }

    fn render_image_surface(&self, path: PathBuf, cx: &mut Context<Self>) -> impl IntoElement {
        let strokes = self.annotation_strokes.clone();
        let current_stroke = self.current_annotation.clone();
        let image_bounds = self.annotation_bounds;
        let state_entity = cx.entity();
        let zoom = self.zoom;
        div()
            .id("image-annotation-surface")
            .relative()
            .when(self.annotation_enabled, |this| this.cursor_crosshair())
            .on_mouse_down(MouseButton::Left, cx.listener(Self::annotation_mouse_down))
            .on_mouse_move(cx.listener(Self::annotation_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::annotation_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::annotation_mouse_up))
            .child(
                div()
                    .on_prepaint(move |bounds, _, cx| {
                        state_entity.update(cx, |this, cx| {
                            if this.annotation_bounds != Some(bounds) {
                                this.annotation_bounds = Some(bounds);
                                cx.notify();
                            }
                        });
                    })
                    .child(
                        img(path)
                            .object_fit(ObjectFit::Contain)
                            .when(zoom == 1.0, |image| image.max_w_full().max_h_full())
                            .when(zoom != 1.0, |image| image.w(relative(zoom))),
                    ),
            )
            .child(
                canvas(
                    move |bounds, _, _| {
                        (
                            strokes.clone(),
                            current_stroke.clone(),
                            image_bounds.or(Some(bounds)),
                        )
                    },
                    move |_, (strokes, current_stroke, bounds), window, _| {
                        for stroke in strokes.iter().chain(current_stroke.iter()) {
                            if let Some(path) =
                                bounds.and_then(|bounds| stroke_path(stroke, bounds))
                            {
                                window.paint_path(path, stroke.color);
                            }
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
    }

    fn render_content(&self, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        if self.kind == DocumentKind::Image {
            return if let Some(path) = self.path.clone() {
                div()
                    .size_full()
                    .overflow_scrollbar()
                    .bg(cx.theme().secondary.opacity(0.25))
                    .child(
                        div()
                            .min_w_full()
                            .min_h_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.render_image_surface(path, cx)),
                    )
                    .into_any_element()
            } else {
                div()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .text_color(cx.theme().muted_foreground)
                    .child("No image loaded")
                    .into_any_element()
            };
        }

        if self.kind == DocumentKind::Xlsx
            || (self.kind == DocumentKind::Csv && self.is_preview_only())
        {
            return match &self.sheet {
                Some(Ok(sheet)) => DataTable::new(sheet)
                    .with_size(px((30. * self.zoom).max(21.)))
                    .bordered(true)
                    .stripe(true)
                    .accessibility_label("Spreadsheet")
                    .into_any_element(),
                Some(Err(error)) => div()
                    .p_3()
                    .text_sm()
                    .text_color(cx.theme().danger)
                    .child(error.clone())
                    .into_any_element(),
                None => div().into_any_element(),
            };
        }

        match self.mode {
            ViewMode::Edit => self.render_editor(compact, cx).into_any_element(),
            ViewMode::Preview => self.render_preview(compact, cx).into_any_element(),
            ViewMode::Split => {
                let group = if compact {
                    v_resizable("document-split-vertical")
                } else {
                    h_resizable("document-split-horizontal")
                };
                let panel = || {
                    resizable_panel().when(compact, |panel| panel.size_range(px(40.)..Pixels::MAX))
                };
                group
                    .child(panel().child(self.render_editor(compact, cx)))
                    .child(panel().child(self.render_preview(compact, cx)))
                    .into_any_element()
            }
        }
    }

    pub fn reading_details(&self, cx: &App) -> (String, String) {
        let stats = self
            .stats
            .get_or_init(|| DocumentStats::count(self.editor.read(cx).value().as_ref()));
        if self.kind == DocumentKind::Json {
            let lines = stats.lines.max(1);
            return (
                format!("{lines} {}", if lines == 1 { "line" } else { "lines" }),
                format!("{} characters", stats.chars),
            );
        }
        (
            format!("{} words", stats.words),
            format!(
                "{} min read · {} lines · {} characters · {} paragraphs",
                stats.words.div_ceil(225),
                stats.lines,
                stats.chars,
                stats.paragraphs
            ),
        )
    }

    fn render_status(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let stats = self
            .stats
            .get_or_init(|| DocumentStats::count(self.editor.read(cx).value().as_ref()));
        let words = stats.words;
        let path = self
            .path
            .as_deref()
            .map(|path| {
                let parent = path.parent().and_then(Path::file_name);
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                match parent {
                    Some(folder) => format!("{}  /  {name}", folder.to_string_lossy()),
                    None => name.into_owned(),
                }
            })
            .unwrap_or_else(|| "Unsaved document".to_string());

        h_flex()
            .flex_none()
            .w_full()
            .h(if compact { px(28.) } else { px(32.) })
            .gap(if compact { px(4.) } else { px(12.) })
            .px(if compact { px(6.) } else { px(12.) })
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .bg(cx.theme().title_bar)
            .border_t_1()
            .border_color(cx.theme().border)
            .child(div().flex_1().min_w_0().truncate().child(path))
            .when_some(
                self.owner.clone().filter(|_| self.path.is_some()),
                |bar, owner| {
                    bar.child(
                        Button::new("copy-document-path")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Copy)
                            .accessibility_label("Copy file path")
                            .tooltip(format!(
                                "Copy file path · {}",
                                self.path.as_deref().unwrap_or(Path::new("")).display()
                            ))
                            .on_click(move |_, window, cx| {
                                _ = owner.update(cx, |app, cx| {
                                    app.copy_file_path(cx);
                                    app.focus_active(window, cx);
                                });
                            }),
                    )
                },
            )
            .when(self.dirty, |this| {
                this.child(
                    div()
                        .flex_none()
                        .text_color(cx.theme().warning)
                        .child("Modified"),
                )
            })
            .when(self.kind.is_text_editable() && !compact, |this| {
                this.child(div().flex_none().child(format!(
                    "{words} words · {} lines · {} chars · {} paragraphs",
                    stats.lines, stats.chars, stats.paragraphs
                )))
            })
            .child(self.render_zoom(compact, cx))
    }
}

impl Render for DocumentView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(drawing) = &self.drawing {
            return drawing.clone().into_any_element();
        }
        if let Some(pdf) = &self.pdf {
            return pdf.clone().into_any_element();
        }
        if self.typewriter_center_pending {
            self.typewriter_center_pending = false;
            cx.on_next_frame(window, |view, _, cx| view.center_typewriter_cursor(cx));
        }
        if let Some(position) = self.position_restore_pending.take() {
            cx.on_next_frame(window, move |view, _, cx| {
                view.apply_position_restore(position, 0, cx);
            });
        }
        let viewport_width = window.viewport_size().width;
        let workspace_width = self
            .owner
            .as_ref()
            .and_then(WeakEntity::upgrade)
            .map(|owner| owner.read(cx).workspace_width(viewport_width))
            .unwrap_or(viewport_width);
        let compact = workspace_width < px(660.);
        let bare = self
            .owner
            .as_ref()
            .and_then(WeakEntity::upgrade)
            .is_some_and(|app| app.read(cx).distraction_free());
        let show_tools = self.kind == DocumentKind::Image && !self.is_svg_image();
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(show_tools && !bare, |surface| {
                surface.child(
                    div()
                        .w_full()
                        .flex_none()
                        .px_2()
                        .py_0p5()
                        .border_b_1()
                        .border_color(cx.theme().border)
                        .child(self.render_image_tools(cx)),
                )
            })
            .when(
                self.kind == DocumentKind::Csv || self.workbook.is_some(),
                |surface| surface.child(self.render_file_actions(cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_content(compact, cx)),
            )
            .when(
                !bare
                    && !matches!(
                        self.kind,
                        DocumentKind::Markdown | DocumentKind::PlainText | DocumentKind::Json
                    ),
                |surface| surface.child(self.render_status(compact, cx)),
            )
            .into_any_element()
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn image_path(raw: &str) -> PathBuf {
    let Some(uri) = raw.strip_prefix("file://") else {
        return PathBuf::from(raw);
    };
    #[cfg(windows)]
    let uri = match uri.as_bytes() {
        [b'/', drive, b':', b'/', ..] if drive.is_ascii_alphabetic() => &uri[1..],
        _ => uri,
    };
    PathBuf::from(percent_decode(uri))
}

fn percent_encoded_byte(bytes: &[u8], index: usize) -> Option<u8> {
    if bytes.get(index) != Some(&b'%') {
        return None;
    }
    let high = hex_value(*bytes.get(index + 1)?)?;
    let low = hex_value(*bytes.get(index + 2)?)?;
    Some(high * 16 + low)
}

pub(crate) fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if let Some(byte) = percent_encoded_byte(bytes, index) {
            decoded.push(byte);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).to_string()
}

fn delimited_table(
    headers: &[String],
    rows: &[Vec<String>],
    separator: &str,
    field: impl Fn(&str) -> String,
) -> String {
    std::iter::once(headers)
        .chain(rows.iter().map(Vec::as_slice))
        .map(|row| {
            row.iter()
                .map(|cell| field(cell))
                .collect::<Vec<_>>()
                .join(separator)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn table_to_csv(headers: &[String], rows: &[Vec<String>]) -> String {
    delimited_table(headers, rows, ",", |cell| {
        if cell.contains(['"', ',', '\n', '\r']) {
            format!("\"{}\"", cell.replace('"', "\"\""))
        } else {
            cell.to_string()
        }
    })
}

fn table_to_tsv(headers: &[String], rows: &[Vec<String>]) -> String {
    delimited_table(headers, rows, "\t", |cell| {
        cell.replace('\t', "\\t")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    })
}

fn uses_mdx_extensions(path: Option<&Path>) -> bool {
    path.and_then(Path::extension)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mdx"))
}

fn markdown_extensions(mdx: bool) -> MarkdownExtensions {
    let mut extensions = MarkdownExtensions::default().frontmatter();
    if mdx {
        extensions = extensions.mdx();
    }
    extensions
        .block_surface("note", |_, cx| alert_surface(cx, cx.theme().info))
        .block_surface("tip", |_, cx| alert_surface(cx, cx.theme().success))
        .block_surface("warning", |_, cx| alert_surface(cx, cx.theme().warning))
        .block_surface("caution", |_, cx| alert_surface(cx, cx.theme().danger))
        .block_surface("important", |_, cx| alert_surface(cx, cx.theme().primary))
}

fn alert_surface(cx: &App, color: Hsla) -> Div {
    v_flex()
        .p_3()
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(color.opacity(0.3))
        .bg(color.opacity(0.08))
}

fn renderable_source(kind: DocumentKind, source: &str) -> Cow<'_, str> {
    if kind == DocumentKind::Markdown {
        expand_wiki_links(source)
    } else {
        Cow::Borrowed("")
    }
}

fn csv_sheet(path: Option<&Path>, source: &str) -> Result<Sheet> {
    let delimiter = if path
        .and_then(Path::extension)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("tsv"))
    {
        b'\t'
    } else {
        b','
    };
    Sheet::delimited(source, delimiter)
}

#[derive(Clone, Copy, PartialEq)]
pub enum JsonAction {
    Validate,
    Format,
    Minify,
}

pub(crate) fn validate_json(source: &str) -> serde_json::Result<()> {
    serde_json::from_str::<serde::de::IgnoredAny>(source).map(|_| ())
}

fn json_error_offset(source: &str, error: &serde_json::Error) -> usize {
    if error.is_eof() {
        return source.len();
    }
    let start: usize = source
        .split_inclusive('\n')
        .take(error.line().saturating_sub(1))
        .map(str::len)
        .sum();
    source.floor_char_boundary((start + error.column().saturating_sub(1)).min(source.len()))
}

// Called only after validation, so nested delimiters are balanced.
pub(crate) fn rewrite_json(source: &str, compact: bool) -> Result<String> {
    anyhow::ensure!(
        source.len() <= MAX_TEXT_BYTES as usize,
        "JSON is too large to format"
    );
    // Re-serializing a map would discard duplicate keys and change number spellings.
    let mut result = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    let mut depth = 0;
    let mut previous = ' ';
    let mut quoted = false;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if quoted {
            result.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        if ch.is_ascii_whitespace() {
            continue;
        }
        if compact {
            result.push(ch);
            quoted = ch == '"';
            continue;
        }
        if matches!(ch, '}' | ']') {
            depth -= 1;
            if !matches!(previous, '{' | '[') {
                result.push('\n');
                result.extend(std::iter::repeat_n(' ', depth * 2));
            }
        }
        result.push(ch);
        match ch {
            '"' => quoted = true,
            ':' => result.push(' '),
            '{' | '[' | ',' => {
                if ch != ',' {
                    depth += 1;
                    anyhow::ensure!(depth <= 128, "JSON is nested too deeply");
                }
                while chars.peek().is_some_and(char::is_ascii_whitespace) {
                    chars.next();
                }
                if ch == ',' || !matches!(chars.peek(), Some('}' | ']')) {
                    result.push('\n');
                    result.extend(std::iter::repeat_n(' ', depth * 2));
                }
            }
            _ => {}
        }
        previous = ch;
        anyhow::ensure!(
            result.len() < MAX_TEXT_BYTES as usize,
            "formatted JSON is too large"
        );
    }
    anyhow::ensure!(
        result.len() < MAX_TEXT_BYTES as usize,
        "formatted JSON is too large"
    );
    if !compact || source.ends_with('\n') {
        result.push('\n');
    }
    Ok(result)
}

fn wiki_link_markup(captures: &regex::Captures<'_>) -> String {
    let target = captures.get(1).map(|m| m.as_str()).unwrap_or_default();
    let label = captures.get(2).map(|m| m.as_str()).unwrap_or(target);
    format!("[{label}](mdpeek-wiki:{})", encode_wiki_target(target))
}

fn expand_wiki_links(source: &str) -> Cow<'_, str> {
    let links = crate::links::wiki_links(source);
    if links.is_empty() {
        return Cow::Borrowed(source);
    }
    let mut output = String::with_capacity(source.len());
    let mut cursor = 0;
    for captures in links {
        let link = captures.get(0).unwrap();
        output.push_str(&source[cursor..link.start()]);
        output.push_str(&wiki_link_markup(&captures));
        cursor = link.end();
    }
    output.push_str(&source[cursor..]);
    Cow::Owned(output)
}

// A task marker is always three ASCII bytes. Reject stale or overlapping preview ranges.
fn task_marker_range(source: &str, rendered: Range<usize>) -> Option<Range<usize>> {
    if rendered.len() != 3 {
        return None;
    }
    let mut start = rendered.start;
    for captures in crate::links::wiki_links(source) {
        let link = captures.get(0)?;
        if link.start() >= start + 3 {
            break;
        }
        let expanded = wiki_link_markup(&captures).len();
        if start < link.start() + expanded {
            return None;
        }
        start -= expanded - link.len();
    }
    let range = start..start + 3;
    matches!(source.get(range.clone()), Some("[ ]" | "[x]" | "[X]")).then_some(range)
}

fn encode_wiki_target(target: &str) -> String {
    let mut out = String::new();
    for byte in target.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn check_disk_version(path: &Path, saved: &[u8]) -> Result<()> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(saved.len() as u64 + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes == saved,
        "the file changed on disk. Use Save As to keep your edits separately"
    );
    Ok(())
}

pub struct DocumentSource {
    text_format: TextFormat,
    kind: DocumentKind,
    text: String,
    workbook: Option<(Workbook, Sheet)>,
}

pub fn read_document(path: &Path) -> Result<DocumentSource> {
    let kind = DocumentKind::from_path(path);
    let mut source = DocumentSource {
        text_format: TextFormat::default(),
        kind,
        text: String::new(),
        workbook: None,
    };
    if kind == DocumentKind::Xlsx {
        let mut workbook = Workbook::open(path)?;
        let sheet = workbook.sheet(0)?;
        source.workbook = Some((workbook, sheet));
    } else if kind.is_text_editable() {
        (source.text, source.text_format) = read_text(path)?;
    }
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::{Path, percent_decode, uses_mdx_extensions};

    #[test]
    fn counts_windows_paragraphs_and_unicode() {
        let stats = super::DocumentStats::count("café\r\n\r\n新");
        assert_eq!(
            (stats.paragraphs, stats.lines, stats.words, stats.chars),
            (2, 3, 2, 9)
        );
    }

    #[test]
    fn ordinary_markdown_borrows_the_source_and_wiki_links_still_resolve() {
        assert!(matches!(
            super::expand_wiki_links("# Field guide"),
            std::borrow::Cow::Borrowed(_)
        ));
        assert_eq!(
            super::expand_wiki_links("[[Field guide|Atlas]]"),
            "[Atlas](mdpeek-wiki:Field%20guide)"
        );
    }

    #[test]
    fn only_mdx_documents_use_mdx_preview_parsing() {
        assert!(uses_mdx_extensions(Some(Path::new("note.mdx"))));
        assert!(uses_mdx_extensions(Some(Path::new("note.MDX"))));
        assert!(!uses_mdx_extensions(Some(Path::new("note.md"))));
        assert!(!uses_mdx_extensions(Some(Path::new("note"))));
        assert!(!uses_mdx_extensions(None));
    }

    #[test]
    fn json_formatting_changes_only_whitespace() {
        let source = r#"{"b":9007199254740993,"b":1e+99,"a":["x\"y",{},[]]}"#;
        let expected = "{\n  \"b\": 9007199254740993,\n  \"b\": 1e+99,\n  \"a\": [\n    \"x\\\"y\",\n    {},\n    []\n  ]\n}\n";
        assert_eq!(super::rewrite_json(source, false).unwrap(), expected);
        assert_eq!(super::rewrite_json(expected, false).unwrap(), expected);
        assert!(super::validate_json("{\"a\":,}").is_err());
    }

    #[test]
    fn text_and_json_outlines_use_original_byte_offsets() {
        let text = "First\ncontinued\n\nRésumé\n\n  Final";
        let paragraphs = super::text_outline(text).headings;
        assert_eq!(paragraphs.len(), 3);
        assert_eq!(&text[paragraphs[1].source.clone()], "Résumé\n");
        let json = r#"{"a":"\"fake\":{","a":{"日":1},"end":false}"#;
        let keys = super::json_outline(json).headings;
        assert_eq!(
            keys.iter()
                .map(|entry| entry.title.as_str())
                .collect::<Vec<_>>(),
            ["a", "a", "日", "end"]
        );
        assert_eq!(keys[2].level, 2);
        assert_eq!(&json[keys[2].source.clone()], r#""日""#);
        assert_ne!(keys[0].source, keys[1].source);
    }

    #[test]
    fn json_minification_preserves_escapes_duplicates_and_precision() {
        let original = r#"{ "α" : "a \" b", "α" : [ 1.00e+23, 9007199254740993 ] }"#;
        super::validate_json(original).unwrap();
        assert_eq!(
            super::rewrite_json(original, true).unwrap(),
            r#"{"α":"a \" b","α":[1.00e+23,9007199254740993]}"#
        );
        let invalid = "{\n  \"café\": ]\n}";
        let err = super::validate_json(invalid).unwrap_err();
        assert_eq!(&invalid[super::json_error_offset(invalid, &err)..], "]\n}");
        for bad in ["[1,]", "true false", r#"{"s":"\q"}"#, "01"] {
            assert!(super::validate_json(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn file_images_decode_spaces_but_relative_paths_stay_literal() {
        assert_eq!(super::image_path("a%20b.png"), Path::new("a%20b.png"));
        let absolute = super::image_path("file:///C:/a%20b.png");
        assert!(absolute.is_absolute());
        assert_eq!(absolute.file_name().unwrap(), "a b.png");
    }

    #[test]
    fn table_exports_handle_carriage_returns_and_delimiters() {
        let headers = ["a".to_owned(), "b".to_owned()];
        let rows = [vec!["one\rtwo".to_owned(), "a,\tb".to_owned()]];
        assert_eq!(
            super::table_to_csv(&headers, &rows),
            "a,b\n\"one\rtwo\",\"a,\tb\""
        );
        assert_eq!(
            super::table_to_tsv(&headers, &rows),
            "a\tb\none\\rtwo\ta,\\tb"
        );
    }

    #[test]
    fn percent_decode_does_not_slice_through_utf8() {
        assert_eq!(percent_decode("100%完了"), "100%完了");
        assert_eq!(percent_decode("caf%C3%A9"), "café");
    }

    #[test]
    fn wiki_links_leave_escaped_and_code_examples_alone() {
        let source = "\\[[a]] and `[[b]]`\n\n~~~\n[[c]]\n~~~\n\n[[d]]";
        assert_eq!(
            super::expand_wiki_links(source),
            source.replace("[[d]]", "[d](mdpeek-wiki:d)")
        );
    }

    #[test]
    fn task_toggles_map_preview_offsets_back_past_wiki_links() {
        let source = "[[Atlas|Field guide]]\n\n- [ ] Write\n\n- [X] Done\n\n[[B]]";
        let rendered = super::expand_wiki_links(source).into_owned();
        for marker in ["[ ]", "[X]"] {
            let start = rendered.find(marker).unwrap();
            let range = super::task_marker_range(source, start..start + 3).unwrap();
            assert_eq!(&source[range], marker);
        }
        let inside = rendered.find("ield").unwrap();
        assert_eq!(super::task_marker_range(source, inside..inside + 3), None);
        // Without wiki links the preview range is the source range.
        assert_eq!(super::task_marker_range("- [ ] Write", 2..5), Some(2..5));
        assert_eq!(super::task_marker_range("- [ ] Write", 0..3), None);
    }
}

#[cfg(test)]
mod outline_tests {
    use super::{DocumentKind, Path, check_disk_version, markdown_outline};

    #[test]
    fn saving_rejects_a_stale_buffer_even_when_the_file_length_matches() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(check_disk_version(&path, saved.as_bytes()).is_ok());
        let stale = saved.replacen("[package]", "[options]", 1);
        assert_ne!(stale, saved);
        assert_eq!(stale.len(), saved.len());
        assert!(check_disk_version(&path, stale.as_bytes()).is_err());
    }

    #[test]
    fn checklist_keeps_open_titles_in_document_order() {
        let outline = markdown_outline(
            DocumentKind::Markdown,
            "- [ ] First\n- [X] Done\n- [ ] Last",
        );
        assert_eq!(outline.open_checklist(), "- [ ] First\n- [ ] Last");
        let finished = markdown_outline(DocumentKind::Markdown, "- [x] Done");
        assert!(finished.open_checklist().is_empty());
        assert_eq!(finished.completed.len(), 1);
    }

    #[test]
    fn outline_separates_finished_tasks_with_navigable_source_ranges() {
        let source = "- [x] Done\n  - [ ] Check *café*\n\n```\n- [ ] example\n```";
        let outline = markdown_outline(DocumentKind::Markdown, source);
        assert_eq!(outline.completed.len(), 1);
        assert_eq!(&source[outline.completed[0].source.clone()], "Done");
        assert_eq!(outline.open_checklist(), "- [ ] Check café");
        assert_eq!(super::open_markdown_tasks(source).len(), 1);
        assert_eq!(outline.tasks.len(), 1);
        assert_eq!(outline.tasks[0].title, "Check café");
        assert_eq!(&source[outline.tasks[0].source.clone()], "Check *café*");
    }

    #[test]
    fn outline_uses_markdown_heading_positions_and_skips_code_and_frontmatter() {
        let source = "---\r\ntitle: Example\r\n---\r\n\r\nReading *plan*\r\n============\r\n\r\n~~~md\r\n# Hidden\r\n~~~\r\n\r\n## Café facts\r\n";
        let headings = markdown_outline(DocumentKind::Markdown, source).headings;
        let entries: Vec<_> = headings
            .iter()
            .map(|heading| {
                (
                    heading.level,
                    heading.title.as_str(),
                    &source[heading.source.clone()],
                )
            })
            .collect();
        assert_eq!(
            entries,
            [
                (1, "Reading plan", "Reading *plan*\r\n============"),
                (2, "Café facts", "## Café facts"),
            ]
        );
    }
}

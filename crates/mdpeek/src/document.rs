use std::{
    cell::OnceCell,
    io::Read as _,
    ops::Range,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::SystemTime,
};

use gpui_kit::component::{
    ActiveTheme as _, ElementExt as _, IconName, Selectable as _, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    clipboard::Clipboard,
    h_flex,
    input::{Editor, EditorState, InputEvent, Position, TabSize},
    resizable::{h_resizable, resizable_panel, v_resizable},
    scroll::ScrollableElement,
    text::{MarkdownExtensions, TextView, TextViewState, TextViewStyle},
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};
use markdown::{ParseOptions, mdast::Node, to_mdast};

use crate::{
    annotation::{AnnotationStroke, normalized_point, save_annotated_png, stroke_path},
    app::Mdpeek,
    editor_format::FormatOperation,
    math::{InlineMathPlugin, MathPlugin},
    mermaid::MermaidPlugin,
    pdf_view::PdfView,
    settings::file_identity,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    Markdown,
    PlainText,
    Code,
    Csv,
    Image,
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
            "txt" | "log" => Self::PlainText,
            "csv" | "tsv" => Self::Csv,
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" | "ico" | "avif" => Self::Image,
            "pdf" => Self::Pdf,
            "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" | "json" | "css" | "scss" | "less"
            | "html" | "htm" | "xml" | "vue" | "svelte" | "yml" | "yaml" | "toml" | "ini"
            | "cfg" | "conf" | "env" | "sh" | "bash" | "py" | "rb" | "go" | "rs" | "java" | "c"
            | "h" | "cpp" | "cs" | "php" | "swift" | "kt" | "scala" | "sql" | "graphql"
            | "proto" | "lua" | "r" | "dart" | "diff" | "patch" => Self::Code,
            _ => Self::Unknown,
        }
    }

    pub fn is_text_editable(self) -> bool {
        !matches!(self, Self::Image | Self::Pdf)
    }

    fn language(self, path: Option<&Path>) -> String {
        if self == Self::Markdown {
            return "markdown".to_string();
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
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

    fn label(self) -> &'static str {
        match self {
            Self::Preview => "Preview",
            Self::Edit => "Edit",
            Self::Split => "Split",
        }
    }
}

pub struct MarkdownHeading {
    pub level: u8,
    pub title: String,
    pub source: Range<usize>,
}

fn markdown_headings(kind: DocumentKind, source: &str) -> Vec<MarkdownHeading> {
    if kind != DocumentKind::Markdown {
        return Vec::new();
    }
    let mut options = ParseOptions::gfm();
    options.constructs.frontmatter = true;
    let Ok(Node::Root(root)) = to_mdast(source, &options) else {
        return Vec::new();
    };
    root.children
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
            (!title.is_empty()).then_some(MarkdownHeading {
                level: heading.depth,
                title,
                source: position.start.offset..position.end.offset,
            })
        })
        .collect()
}

pub struct DocumentView {
    pub path: Option<PathBuf>,
    pub kind: DocumentKind,
    editor: Entity<EditorState>,
    preview: Entity<TextViewState>,
    headings: OnceCell<Vec<MarkdownHeading>>,
    mode: ViewMode,
    saved_value: String,
    dirty: bool,
    pdf: Option<Entity<PdfView>>,
    modified_at: Option<SystemTime>,
    preview_zoom: f32,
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
        content: impl Into<String>,
        kind: DocumentKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let content = content.into();
        let language = kind.language(path.as_deref());
        let editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .language(language)
                .line_number(true)
                .indent_guides(true)
                .folding(true)
                .tab_size(TabSize {
                    tab_size: 2,
                    ..Default::default()
                })
                .searchable(true)
                .placeholder("Write Markdown…")
                .default_value(content.clone());
            if kind == DocumentKind::Markdown {
                state.lsp_mut().completion_provider =
                    Some(crate::completion::MarkdownCompletions::provider());
            }
            state
        });
        let preview_source = renderable_source(kind, &content);
        let preview = cx.new(|cx| TextViewState::markdown(preview_source.as_str(), cx));
        let mut subscriptions = vec![cx.subscribe(&editor, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let value = this.editor.read(cx).value().to_string();
                this.dirty = value != this.saved_value;
                this.refresh_preview(&value, cx);
                cx.notify();
            }
        })];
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

        Self {
            path: path.clone(),
            kind,
            editor,
            preview,
            mode: match kind {
                DocumentKind::Markdown => ViewMode::Split,
                DocumentKind::Csv | DocumentKind::Image | DocumentKind::Pdf => ViewMode::Preview,
                _ => ViewMode::Edit,
            },
            headings: OnceCell::new(),
            saved_value: content,
            dirty: false,
            pdf,
            modified_at: path
                .as_ref()
                .and_then(|path| std::fs::metadata(path).ok())
                .and_then(|metadata| metadata.modified().ok()),
            preview_zoom: 1.0,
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

    pub fn untitled(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(None, String::new(), DocumentKind::Markdown, window, cx)
    }

    pub fn title(&self) -> SharedString {
        self.path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled")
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

    pub fn editor_focus(&self, cx: &App) -> Option<FocusHandle> {
        if let Some(pdf) = &self.pdf {
            return Some(pdf.read(cx).focus());
        }
        (self.kind.is_text_editable() && self.mode != ViewMode::Preview)
            .then(|| self.editor.focus_handle(cx))
    }

    pub fn externally_changed(&self) -> bool {
        let Some(path) = &self.path else {
            return false;
        };
        let Ok(modified) = std::fs::metadata(path).and_then(|metadata| metadata.modified()) else {
            return false;
        };
        self.modified_at.is_none_or(|known| modified != known)
    }

    pub fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.preview_zoom = (self.preview_zoom - 0.25).max(0.5);
        cx.notify();
    }

    pub fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.preview_zoom = (self.preview_zoom + 0.25).min(4.0);
        cx.notify();
    }

    pub fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.preview_zoom = 1.0;
        cx.notify();
    }

    pub fn headings(&self, cx: &App) -> &[MarkdownHeading] {
        self.headings
            .get_or_init(|| markdown_headings(self.kind, &self.value(cx)))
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
        self.headings.take();
        let preview_source = renderable_source(self.kind, value);
        self.preview
            .update(cx, |preview, cx| preview.set_text(&preview_source, cx));
    }

    pub fn reveal_offset(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode == ViewMode::Preview {
            self.set_mode(ViewMode::Edit, cx);
        }
        self.editor.update(cx, |editor, cx| {
            let value = editor.value();
            let mut offset = offset.min(value.len());
            while offset > 0 && !value.is_char_boundary(offset) {
                offset -= 1;
            }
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

    pub fn toggle_task(
        &mut self,
        checked: bool,
        marker_range: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut value = self.editor.read(cx).value().to_string();
        if marker_range.end > value.len()
            || !value.is_char_boundary(marker_range.start)
            || !value.is_char_boundary(marker_range.end)
        {
            return;
        }
        value.replace_range(marker_range, if checked { "[x]" } else { "[ ]" });
        self.editor.update(cx, |editor, cx| {
            editor.set_value(value.clone(), window, cx);
        });
        self.dirty = value != self.saved_value;
        self.refresh_preview(&value, cx);
        cx.notify();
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

    pub fn apply_editor_settings(
        &mut self,
        settings: &crate::settings::AppSettings,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editor.update(cx, |editor, cx| {
            editor.set_line_number(settings.editor_line_numbers, window, cx);
            editor.set_soft_wrap(settings.editor_word_wrap, window, cx);
        });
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

    pub fn show_preview(&mut self, cx: &mut Context<Self>) {
        if self.kind != DocumentKind::Image {
            self.mode = ViewMode::Preview;
            cx.notify();
        }
    }

    fn set_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        if self.kind.is_text_editable() && self.mode != mode {
            self.mode = mode;
            cx.notify();
        }
    }

    pub fn save(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<()> {
        anyhow::ensure!(self.kind.is_text_editable(), "this document uses Save copy");
        let kind = DocumentKind::from_path(&path);
        anyhow::ensure!(
            kind != DocumentKind::Pdf,
            "use Export PDF to create a PDF from text"
        );
        if self.path.as_ref().is_some_and(|original| {
            original == &path
                || file_identity(original) == file_identity(&path)
                || same_file::is_same_file(original, &path).unwrap_or(false)
        }) {
            check_disk_version(&path, &self.saved_value)?;
        }
        let value = self.value(cx);
        std::fs::write(&path, &value)?;
        if kind != self.kind {
            self.kind = kind;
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

    pub fn reload_from_disk(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let Some(path) = self.path.clone() else {
            return Ok(());
        };
        if let Some(pdf) = &self.pdf {
            pdf.update(cx, |pdf, cx| pdf.reload(window, cx))?;
            self.modified_at = std::fs::metadata(&path)
                .and_then(|metadata| metadata.modified())
                .ok();
            return Ok(());
        }
        let content = std::fs::read_to_string(&path)?;
        self.editor.update(cx, |editor, cx| {
            editor.set_value(content.clone(), window, cx);
        });
        self.refresh_preview(&content, cx);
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

    fn format_button(
        id: &'static str,
        label: &'static str,
        tooltip: &'static str,
        operation: FormatOperation,
        cx: &mut Context<Self>,
    ) -> Button {
        Button::new(id)
            .ghost()
            .xsmall()
            .label(label)
            .tooltip(tooltip)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_formatting(operation, window, cx);
            }))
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

    fn render_document_tools(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_1()
            .items_center()
            .flex_wrap()
            .when(
                self.kind == DocumentKind::Markdown && self.mode != ViewMode::Preview,
                |this| {
                    this.child(Self::format_button(
                        "fmt-bold",
                        "B",
                        "Bold",
                        FormatOperation::Bold,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-italic",
                        "I",
                        "Italic",
                        FormatOperation::Italic,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-strike",
                        "S",
                        "Strikethrough",
                        FormatOperation::Strikethrough,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-code",
                        "<>",
                        "Inline code",
                        FormatOperation::InlineCode,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-link",
                        "Link",
                        "Insert link",
                        FormatOperation::Link,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-ul",
                        "• List",
                        "Bulleted list",
                        FormatOperation::BulletList,
                        cx,
                    ))
                    .child(Self::format_button(
                        "fmt-table",
                        "Table",
                        "Insert table",
                        FormatOperation::Table,
                        cx,
                    ))
                    .when(!compact, |this| {
                        this.child(Self::format_button(
                            "fmt-ol",
                            "1. List",
                            "Numbered list",
                            FormatOperation::OrderedList,
                            cx,
                        ))
                        .child(Self::format_button(
                            "fmt-task",
                            "Task",
                            "Task list",
                            FormatOperation::TaskList,
                            cx,
                        ))
                        .child(Self::format_button(
                            "fmt-quote",
                            "Quote",
                            "Blockquote",
                            FormatOperation::Quote,
                            cx,
                        ))
                        .child(Self::format_button(
                            "fmt-fence",
                            "{ }",
                            "Code block",
                            FormatOperation::CodeBlock,
                            cx,
                        ))
                        .child(Self::format_button(
                            "fmt-hr",
                            "HR",
                            "Horizontal rule",
                            FormatOperation::HorizontalRule,
                            cx,
                        ))
                    })
                },
            )
            .when(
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

    fn render_toolbar(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let compact = width < px(320.);
        let button_padding = if compact { px(3.) } else { px(8.) };
        let zoom_button_size = if compact { px(24.) } else { px(28.) };
        let mode_buttons = [ViewMode::Edit, ViewMode::Split, ViewMode::Preview]
            .into_iter()
            .map(|mode| {
                Button::new(mode.label())
                    .ghost()
                    .xsmall()
                    .h_7()
                    .px(button_padding)
                    .selected(self.mode == mode)
                    .toggled(self.mode == mode)
                    .when(self.mode == mode, |button| {
                        button
                            .bg(theme.list_active)
                            .text_color(theme.tab_active_foreground)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .label(mode.label())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_mode(mode, cx);
                        if let Some(focus) = this.editor_focus(cx) {
                            window.defer(cx, move |window, cx| focus.focus(window, cx));
                        }
                    }))
            });
        v_flex()
            .w_full()
            .flex_none()
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.title_bar)
            .child(
                h_flex()
                    .w_full()
                    .flex_none()
                    .min_h(px(46.))
                    .px(if compact { px(4.) } else { px(12.) })
                    .py_1()
                    .gap_1p5()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .when(self.kind.is_text_editable(), |toolbar| {
                        toolbar.child(
                            h_flex()
                                .flex_none()
                                .gap_0p5()
                                .p_0p5()
                                .rounded(theme.radius + px(2.))
                                .bg(theme.muted)
                                .children(mode_buttons),
                        )
                    })
                    .child(
                        h_flex()
                            .ml_auto()
                            .flex_none()
                            .gap_0p5()
                            .child(
                                Button::new("zoom-out")
                                    .ghost()
                                    .xsmall()
                                    .size(zoom_button_size)
                                    .label("−")
                                    .accessibility_label("Zoom out")
                                    .tooltip("Zoom out")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.preview_zoom = (this.preview_zoom - 0.25).max(0.5);
                                        cx.notify();
                                    })),
                            )
                            .when(!compact, |this| {
                                this.child(
                                    Button::new("zoom-reset")
                                        .ghost()
                                        .xsmall()
                                        .h_7()
                                        .label(format!("{:.0}%", self.preview_zoom * 100.0))
                                        .accessibility_label("Reset zoom to 100%")
                                        .tooltip("Reset zoom to 100%")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.preview_zoom = 1.0;
                                            cx.notify();
                                        })),
                                )
                            })
                            .child(
                                Button::new("zoom-in")
                                    .ghost()
                                    .xsmall()
                                    .size(zoom_button_size)
                                    .label("+")
                                    .accessibility_label("Zoom in")
                                    .tooltip("Zoom in")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.preview_zoom = (this.preview_zoom + 0.25).min(4.0);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .when(
                (self.kind == DocumentKind::Markdown && self.mode != ViewMode::Preview)
                    || (self.kind == DocumentKind::Image && !self.is_svg_image()),
                |toolbar| {
                    toolbar.child(
                        div()
                            .w_full()
                            .px(if compact { px(4.) } else { px(12.) })
                            .pb_1()
                            .child(self.render_document_tools(width < px(560.), cx)),
                    )
                },
            )
    }

    fn render_editor(&self, cx: &App) -> impl IntoElement {
        let background = cx.theme().title_bar;
        div().size_full().bg(background).pt_3().px_1().child(
            Editor::new(&self.editor)
                .h(relative(1.))
                .text_size(px(14.))
                .line_height(relative(1.55))
                .p_0()
                .border_0()
                .bg(background),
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
        let reading_size = px(17.5 * self.preview_zoom);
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
                        1 => 1.85,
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
                        let path = PathBuf::from(raw.strip_prefix("file://").unwrap_or(raw));
                        let path = if path.is_absolute() {
                            path
                        } else {
                            base.join(path)
                        };
                        ImageSource::from(path)
                    }
                })
                .markdown_extensions(markdown_extensions())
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
                            let target = decode_wiki_target(encoded);
                            let target = if Path::new(&target).extension().is_some() {
                                target
                            } else {
                                format!("{target}.md")
                            };
                            let path = base
                                .as_ref()
                                .map(|base| base.join(&target))
                                .unwrap_or_else(|| PathBuf::from(&target));
                            _ = owner.update(cx, |app, cx| app.open_path(path, window, cx));
                        } else if url.starts_with("http://")
                            || url.starts_with("https://")
                            || url.starts_with("mailto:")
                        {
                            cx.open_url(url);
                        } else if let Some(fragment) = url.strip_prefix('#') {
                            _ = document_entity.update(cx, |document, cx| {
                                document.reveal_fragment(fragment, window, cx);
                            });
                        } else {
                            let raw = url.as_str();
                            let target = raw
                                .split('#')
                                .next()
                                .unwrap_or(raw)
                                .split('?')
                                .next()
                                .unwrap_or(raw);
                            if target.is_empty() {
                                return;
                            }
                            let decoded = crate::links::percent_decode(target);
                            let path = base
                                .as_ref()
                                .map(|base| base.join(&decoded))
                                .unwrap_or_else(|| PathBuf::from(&decoded));
                            if path.exists()
                                && let Some(owner) = owner.clone()
                            {
                                _ = owner.update(cx, |app, cx| app.open_path(path, window, cx));
                            }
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
                .text_size(rems(self.preview_zoom))
                .when(markdown, |view| {
                    view.font_family(reading_font(cx))
                        .text_size(reading_size)
                        .line_height(relative(1.65))
                })
                .w_full()
                .px(if compact { px(14.) } else { px(28.) })
                .py(if compact { px(10.) } else { px(24.) })
                .scrollable(true)
                .selectable(true)
                .bg(cx.theme().background),
        )
    }

    fn render_image_surface(&self, path: PathBuf, cx: &mut Context<Self>) -> impl IntoElement {
        let strokes = self.annotation_strokes.clone();
        let current_stroke = self.current_annotation.clone();
        let image_bounds = self.annotation_bounds;
        let state_entity = cx.entity();
        let zoom = self.preview_zoom;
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

        match self.mode {
            ViewMode::Edit => self.render_editor(cx).into_any_element(),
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
                    .child(panel().child(self.render_editor(cx)))
                    .child(panel().child(self.render_preview(compact, cx)))
                    .into_any_element()
            }
        }
    }

    fn render_status(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let value = self.editor.read(cx).value().to_string();
        let words = value.split_whitespace().count();
        let paragraphs = value
            .split("\n\n")
            .filter(|part| !part.trim().is_empty())
            .count();
        let path = self
            .path
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "Unsaved document".to_string());

        h_flex()
            .flex_none()
            .w_full()
            .h(if compact { px(28.) } else { px(32.) })
            .gap_3()
            .px_3()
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
                            .tooltip("Copy file path")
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
                    "{} lines · {words} words · {} chars · {paragraphs} paragraphs",
                    value.lines().count(),
                    value.chars().count()
                )))
            })
            .when(self.kind == DocumentKind::Markdown && words > 0, |this| {
                this.child(
                    div()
                        .flex_none()
                        .child(format!("{} min read", words.div_ceil(225))),
                )
            })
    }
}

impl Render for DocumentView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(pdf) = &self.pdf {
            return pdf.clone().into_any_element();
        }
        let viewport_width = window.viewport_size().width;
        let workspace_width = self
            .owner
            .as_ref()
            .and_then(WeakEntity::upgrade)
            .map(|owner| owner.read(cx).workspace_width(viewport_width))
            .unwrap_or(viewport_width);
        let compact = workspace_width < px(560.);
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.render_toolbar(workspace_width, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(self.render_content(compact, cx)),
            )
            .child(self.render_status(compact, cx))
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

fn percent_encoded_byte(bytes: &[u8], index: usize) -> Option<u8> {
    if bytes.get(index) != Some(&b'%') {
        return None;
    }
    let high = hex_value(*bytes.get(index + 1)?)?;
    let low = hex_value(*bytes.get(index + 2)?)?;
    Some(high * 16 + low)
}

fn percent_decode(value: &str) -> String {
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

fn reading_font(cx: &App) -> SharedString {
    static FAMILY: OnceLock<Option<SharedString>> = OnceLock::new();
    FAMILY
        .get_or_init(|| {
            let installed = cx.text_system().all_font_names();
            [
                "Georgia",
                "Bitstream Charter",
                "Noto Serif",
                "Liberation Serif",
                "DejaVu Serif",
            ]
            .into_iter()
            .find(|family| installed.iter().any(|name| name == family))
            .map(SharedString::from)
        })
        .clone()
        .unwrap_or_else(|| cx.theme().font_family.clone())
}

fn table_to_csv(headers: &[String], rows: &[Vec<String>]) -> String {
    let field = |cell: &str| {
        if cell.contains(['"', ',', '\n']) {
            format!("\"{}\"", cell.replace('"', "\"\""))
        } else {
            cell.to_string()
        }
    };
    let line = |cells: &[String]| {
        cells
            .iter()
            .map(|cell| field(cell))
            .collect::<Vec<_>>()
            .join(",")
    };
    std::iter::once(line(headers))
        .chain(rows.iter().map(|row| line(row)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn table_to_tsv(headers: &[String], rows: &[Vec<String>]) -> String {
    let field = |cell: &str| {
        cell.replace('\t', "\\t")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    };
    let line = |cells: &[String]| {
        cells
            .iter()
            .map(|cell| field(cell))
            .collect::<Vec<_>>()
            .join("\t")
    };
    std::iter::once(line(headers))
        .chain(rows.iter().map(|row| line(row)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn markdown_extensions() -> MarkdownExtensions {
    MarkdownExtensions::default()
        .frontmatter()
        .mdx()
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

fn renderable_source(kind: DocumentKind, source: &str) -> String {
    if kind == DocumentKind::Markdown {
        return expand_wiki_links(source);
    }
    if kind != DocumentKind::Csv {
        return source.to_string();
    }
    crate::csv::to_markdown_table(source)
}

fn expand_wiki_links(source: &str) -> String {
    static WIKI_RE: OnceLock<regex::Regex> = OnceLock::new();
    let regex = WIKI_RE.get_or_init(|| {
        regex::Regex::new(r"\[\[([^\]|]+)(?:\|([^\]]+))?\]]").expect("wiki link regex")
    });
    regex
        .replace_all(source, |captures: &regex::Captures<'_>| {
            let target = captures.get(1).map(|m| m.as_str()).unwrap_or_default();
            let label = captures.get(2).map(|m| m.as_str()).unwrap_or(target);
            format!("[{label}](mdpeek-wiki:{})", encode_wiki_target(target))
        })
        .into_owned()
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

fn decode_wiki_target(encoded: &str) -> String {
    let bytes = encoded.as_bytes();
    let mut out = Vec::new();
    let mut ix = 0;
    while ix < bytes.len() {
        if let Some(value) = percent_encoded_byte(bytes, ix) {
            out.push(value);
            ix += 3;
            continue;
        }
        out.push(bytes[ix]);
        ix += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn check_disk_version(path: &Path, saved: &str) -> Result<()> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(saved.len() as u64 + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes == saved.as_bytes(),
        "the file changed on disk. Use Save As to keep your edits separately"
    );
    Ok(())
}

pub fn read_document(path: &Path) -> Result<(String, DocumentKind)> {
    const MAX_TEXT_BYTES: u64 = 32 * 1024 * 1024;
    let kind = DocumentKind::from_path(path);
    let content = if !kind.is_text_editable() {
        String::new()
    } else {
        let size = std::fs::metadata(path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        if size > MAX_TEXT_BYTES {
            anyhow::bail!("file is too large to edit ({size} bytes, limit is {MAX_TEXT_BYTES})");
        }
        std::fs::read_to_string(path)?
    };
    Ok((content, kind))
}

#[cfg(test)]
mod tests {
    use super::percent_decode;

    #[test]
    fn percent_decode_does_not_slice_through_utf8() {
        assert_eq!(percent_decode("100%完了"), "100%完了");
        assert_eq!(percent_decode("caf%C3%A9"), "café");
    }
}

#[cfg(test)]
mod outline_tests {
    use super::{DocumentKind, Path, check_disk_version, markdown_headings};

    #[test]
    fn saving_rejects_a_stale_buffer_even_when_the_file_length_matches() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(check_disk_version(&path, &saved).is_ok());
        let stale = saved.replacen("[package]", "[options]", 1);
        assert_ne!(stale, saved);
        assert_eq!(stale.len(), saved.len());
        assert!(check_disk_version(&path, &stale).is_err());
    }

    #[test]
    fn outline_uses_markdown_heading_positions_and_skips_code_and_frontmatter() {
        let source = "---\r\ntitle: Example\r\n---\r\n\r\nReading *plan*\r\n============\r\n\r\n~~~md\r\n# Hidden\r\n~~~\r\n\r\n## Café facts\r\n";
        let headings = markdown_headings(DocumentKind::Markdown, source);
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

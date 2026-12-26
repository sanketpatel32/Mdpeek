use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    io::Write as _,
    path::{Path as StdPath, PathBuf},
    rc::Rc,
    sync::{Arc, LazyLock},
    time::{SystemTime, UNIX_EPOCH},
};

use gpui_kit::base::LogicalStyledExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, ElementExt as _, Icon, IconName, Selectable as _,
    Sizable as _, StyledExt as _, Theme, ThemeMode, WindowExt as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    command::{Command, CommandGroup, CommandItem, CommandState},
    dialog::DialogFooter,
    h_flex,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    list::ListItem,
    menu::{ContextMenuExt as _, DropdownMenu as _, PopupMenu, PopupMenuItem},
    notification::Notification,
    scroll::ScrollableElement,
    tab::{Tab, TabBar},
    tree::{TreeState, tree},
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::document::{DocumentKind, DocumentView, JsonAction, ViewMode, read_document};
use crate::export::{
    markdown_to_html_document, markdown_to_html_document_with_base, markdown_to_pdf,
    markdown_to_plain_text,
};
use crate::settings::{
    AppSettings, PageWidth, SessionState, file_identity, load_session, load_settings, recent_files,
    save_session, save_settings, unique_existing_files,
};
use crate::table::{MarkdownTable, emit_table};
use crate::workspace::{
    SearchMatch, WorkspaceTask, build_file_items, collect_files, collect_workspace_tasks,
    file_tree_id, find_backlinks, resolve_tree_path, search_files, write_file_atomically,
};

mod spaces;
use spaces::{LiveSpace, OtherSpace};

actions!(
    mdpeek,
    [
        NewTab,
        NewDrawing,
        OpenFile,
        OpenSettings,
        NavigateBack,
        NavigateForward,
        ZoomIn,
        ZoomOut,
        ZoomReset,
        QuickOpen,
        QuickOpenPick,
        CommandPalette,
        CommandPalettePick,
        SnippetPicker,
        SnippetPick,
        TemplatePick,
        VersionPick,
        EditTable,
        GoToLine,
        DuplicateLines,
        MoveLinesUp,
        MoveLinesDown,
        JoinLines,
        SortLinesAscending,
        SortLinesDescending,
        UppercaseSelection,
        LowercaseSelection,
        TitleCaseSelection,
        ToggleCaseSelection,
        InsertToc,
        InsertDate,
        ItalicSelection,
        InlineCodeSelection,
        LinkSelection,
        StrikethroughSelection,
        QuoteSelection,
        CheckLinks,
        DailyNote,
        WorkspaceSearch,
        WorkspaceSearchPick,
        WorkspaceReplace,
        WorkspaceTasks,
        WorkspaceTaskPick,
        FindBacklinks,
        BacklinkPick,
        ToggleReading,
        ToggleFocus,
        ToggleTerminal,
        ToggleTypewriter,
        OpenFolder,
        Save,
        SaveAs,
        CloseTab,
        CloseOtherTabs,
        CloseTabsToRight,
        CloseAllTabs,
        ToggleEdit,
        ToggleSidebar,
        ToggleTheme,
        ReloadFile,
        ReopenClosedTab,
        ExportHtml,
        CopyHtml,
        CopyPlainText,
        OpenInBrowser,
        ExportText,
        ExportPdf,
        NextTab,
        PreviousTab,
        Quit
    ]
);

struct UpdateReadyNotification;

#[derive(Clone, Copy)]
struct FocusSession {
    target: ViewMode,
    previous: ViewMode,
}

impl FocusSession {
    fn toggle(current: Option<Self>, target: ViewMode, layout: ViewMode) -> Option<Self> {
        if current.is_some_and(|session| session.target == target) {
            return None;
        }
        Some(Self {
            target,
            previous: current.map_or(layout, |session| session.previous),
        })
    }
}

#[cfg(test)]
mod focus_tests {
    use super::{FocusSession, ViewMode};

    #[test]
    fn switching_between_reading_and_writing_preserves_the_original_layout() {
        let writing = FocusSession::toggle(None, ViewMode::Edit, ViewMode::Split);
        let reading = FocusSession::toggle(writing, ViewMode::Preview, ViewMode::Edit);
        assert_eq!(reading.unwrap().previous, ViewMode::Split);
        assert!(FocusSession::toggle(reading, ViewMode::Preview, ViewMode::Preview).is_none());
    }
}

pub struct Mdpeek {
    space: LiveSpace,
    other_spaces: Vec<OtherSpace>,
    active_space: usize,
    tab_scroll: ScrollHandle,
    tab_layout: Option<(Pixels, usize, usize)>,
    visible_pdf: Option<Entity<crate::pdf_view::PdfView>>,
    visible_drawing: Option<Entity<crate::drawing_view::DrawingView>>,
    pinned_paths: Vec<PathBuf>,
    welcome_pins: bool,
    recent_paths: Vec<PathBuf>,
    restoring: bool,
    tree_state: Entity<TreeState>,
    status_message: Option<SharedString>,
    quick_open: Entity<CommandState>,
    workspace_search: Entity<CommandState>,
    command_palette: Entity<CommandState>,
    snippet_picker: Entity<CommandState>,
    version_picker: Entity<CommandState>,
    templates_picker: Entity<CommandState>,
    search_results: Vec<SearchMatch>,
    focus_session: Option<FocusSession>,
    settings: AppSettings,
    update_checking: bool,
    ready_update: Option<crate::updater::PreparedUpdate>,
    quitting: bool,
    focus_handle: FocusHandle,
}

fn snippet_entries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Note callout", "> [!NOTE]\nUseful information.\n"),
        ("Warning callout", "> [!WARNING]\nImportant caution.\n"),
        ("Task list", "- [ ] First task\n- [ ] Second task\n"),
        (
            "Table",
            "| Column | Value |\n| --- | --- |\n| Item | Text |\n",
        ),
        ("Code block", "```rust\n\n```\n"),
        ("Inline math", "$E = mc^2$"),
        ("Block math", "$$\nE = mc^2\n$$\n"),
        (
            "Mermaid diagram",
            "```mermaid\nflowchart TD\n  A[Start] --> B[Done]\n```\n",
        ),
        ("Frontmatter", "---\ntitle: Document\ntags: []\n---\n\n"),
        (
            "Details disclosure",
            "<details>\n<summary>More</summary>\n\nHidden details.\n\n</details>\n",
        ),
        (
            "Footnote",
            "Text with a footnote.[^1]\n\n[^1]: Footnote text.\n",
        ),
        ("Link", "[Link text](https://example.com)"),
        ("Image", "![Alt text](image.png)"),
    ]
}

fn command_palette_entries() -> Vec<(&'static str, &'static str)> {
    vec![
        ("New document", "Ctrl+N"),
        ("Open file", "Ctrl+O"),
        ("Open folder", "Ctrl+Shift+E"),
        ("Quick open", "Ctrl+P"),
        ("Search workspace", "Ctrl+Shift+F"),
        ("Insert snippet", "Ctrl+Shift+S"),
        ("Edit table at cursor", "Ctrl+Alt+M"),
        ("Replace in workspace", "Ctrl+Shift+R"),
        ("Open today's daily note", "Ctrl+Shift+D"),
        ("Check document links", "Ctrl+Alt+I"),
        ("Save", "Ctrl+S"),
        ("Save as", "Ctrl+Alt+S"),
        ("Reload file", "Ctrl+R"),
        ("Reopen closed tab", "Ctrl+Alt+T"),
        ("Toggle edit/preview", "Ctrl+E"),
        ("Toggle sidebar", "Ctrl+B"),
        ("Toggle reading mode", "F11"),
        ("Toggle theme", "Ctrl+Shift+L"),
        ("Export HTML", "Ctrl+Shift+H"),
        ("Copy as HTML", ""),
        ("Copy as plain text", ""),
        ("Open rendered document in browser", ""),
        ("Export plain text", "Ctrl+Shift+T"),
        ("Export PDF", "Ctrl+Shift+P"),
        ("Go to line", "Ctrl+G"),
        ("Duplicate line", "Ctrl+D"),
        ("Move line up", "Alt+Up"),
        ("Move line down", "Alt+Down"),
        ("Join line with next", "Ctrl+J"),
        ("Sort lines A to Z", ""),
        ("Sort lines Z to A", ""),
        ("UPPERCASE selection", ""),
        ("lowercase selection", ""),
        ("Title Case selection", ""),
        ("tOGGLE cASE selection", ""),
        ("Insert table of contents", ""),
        ("Insert today's date", ""),
        ("Zoom in", "Ctrl++"),
        ("Zoom out", "Ctrl+-"),
        ("Reset zoom", "Ctrl+0"),
        ("Back", "Alt+Left"),
        ("Forward", "Alt+Right"),
        ("Close other tabs", ""),
        ("Close tabs to the right", ""),
        ("Close all tabs", ""),
        ("Close tab", "Ctrl+W"),
        ("Open settings", "Ctrl+,"),
        ("Quit", "Ctrl+Q"),
        ("Copy file path", ""),
        ("Toggle terminal", "Ctrl+Shift+Backtick"),
        ("New Space", ""),
        ("Edit Markdown", ""),
        ("Split Markdown", ""),
        ("Preview Markdown", ""),
        (
            "Toggle typewriter scrolling",
            if cfg!(target_os = "macos") {
                "Ctrl+Cmd+T"
            } else {
                "Alt+Shift+T"
            },
        ),
        ("Document version history", ""),
        ("Check for updates", ""),
        ("Install downloaded update", ""),
        ("Toggle focus mode", "Ctrl+Shift+Enter"),
        ("New from template", ""),
        ("Save as template", ""),
        ("Pin or unpin current file", ""),
        ("New text file", ""),
        ("New JSON file", ""),
        ("New Excalidraw drawing", ""),
        ("Task Inbox", ""),
        ("Find Backlinks", ""),
    ]
}

#[derive(Clone, Copy)]
enum TableOperation {
    None,
    AddRow,
    AddColumn,
    RemoveRow(usize),
    MoveRow(usize, bool),
    RemoveColumn(usize),
    MoveColumn(usize, bool),
    CycleAlignment(usize),
}

impl TableOperation {
    fn reopens_editor(self) -> bool {
        !matches!(self, Self::None)
    }

    fn status_message(self) -> &'static str {
        match self {
            Self::None => "Updated table",
            Self::AddRow => "Added table row",
            Self::AddColumn => "Added table column",
            Self::RemoveRow(_) => "Removed table row",
            Self::MoveRow(_, _) => "Moved table row",
            Self::RemoveColumn(_) => "Removed table column",
            Self::MoveColumn(_, _) => "Moved table column",
            Self::CycleAlignment(_) => "Changed column alignment",
        }
    }
}

#[derive(Clone, Copy)]
enum EditorLineOperation {
    Duplicate,
    MoveUp,
    MoveDown,
    Join,
}

#[derive(Clone, Copy)]
enum SettingsToggle {
    LineNumbers,
    WordWrap,
    Autosave,
    AutoUpdate,
    Typewriter,
    VersionHistory,
    PageWidth(PageWidth),
}

#[derive(Clone, Copy)]
enum ZoomOperation {
    In,
    Out,
    Reset,
}

static LOGO: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../../../app-icon.png").to_vec(),
    ))
});

fn apply_theme(mode: ThemeMode, cx: &mut App) {
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        let dark = theme.is_dark();
        let color = |light, night| Hsla::from(rgb(if dark { night } else { light }));

        theme.background = color(0xfefefd, 0x1b1c1e);
        theme.foreground = color(0x232528, 0xe4e5e7);
        theme.title_bar = color(0xf7f7f5, 0x222326);
        theme.sidebar = color(0xf6f6f4, 0x161719);
        theme.sidebar_border = color(0xe3e4e1, 0x323438);
        theme.sidebar_foreground = theme.foreground;
        theme.popover = theme.title_bar;
        theme.popover_foreground = theme.foreground;
        theme.border = color(0xe5e6e4, 0x34363a);
        theme.muted = color(0xeceeef, 0x2a2c30);
        theme.muted_foreground = color(0x5c646f, 0xabb0b8);
        theme.accent = theme.muted;
        theme.accent_foreground = theme.foreground;

        theme.primary = color(0x205eb8, 0x99c4ff);
        theme.primary_foreground = color(0xffffff, 0x142036);
        theme.primary_hover = color(0x184e9e, 0xb3d5ff);
        theme.primary_active = color(0x173e7b, 0x81b3f6);
        theme.button_primary = theme.primary;
        theme.button_primary_foreground = theme.primary_foreground;
        theme.button_primary_hover = theme.primary_hover;
        theme.button_primary_active = theme.primary_active;
        theme.ring = theme.primary;
        theme.link = theme.primary;
        theme.list_active = color(0xe5effb, 0x24354a);
        theme.list_active_border = color(0xc5d9f2, 0x38577e);
        theme.list_hover = theme.muted;
        theme.tab_foreground = theme.muted_foreground;
        theme.tab_active_foreground = theme.foreground;
        theme.radius = px(6.);
        theme.radius_lg = px(10.);

        let editor_background = theme.background;
        let editor_foreground = theme.foreground;
        let line_number = theme.muted_foreground;
        let active_line = theme.title_bar;
        let editor = &mut Arc::make_mut(&mut theme.highlight_theme).style;
        editor.syntax.title = editor.syntax.emphasis_strong;
        editor.editor_background = Some(editor_background);
        editor.editor_gutter_background = Some(editor_background);
        editor.editor_foreground = Some(editor_foreground);
        editor.editor_active_line = Some(active_line);
        editor.editor_line_number = Some(line_number);
        editor.editor_active_line_number = Some(editor_foreground);
    });
}

fn pin_index(pins: &[PathBuf], path: &StdPath) -> Option<usize> {
    if pins.is_empty() {
        return None;
    }
    let identity = file_identity(path);
    pins.iter()
        .position(|pin| pin == path || file_identity(pin) == identity)
}

#[cfg(test)]
mod pin_tests {
    use super::{StdPath, pin_index};

    #[test]
    fn pins_follow_the_same_file_through_alternate_paths() {
        let dir = StdPath::new(env!("CARGO_MANIFEST_DIR"));
        let pins = [dir.join("Cargo.toml")];
        assert_eq!(pin_index(&pins, &dir.join("src/../Cargo.toml")), Some(0));
        assert_eq!(pin_index(&pins, &dir.join("src/main.rs")), None);
    }
}

fn quick_open_item(path: &StdPath) -> CommandItem {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let folder = path.parent().map(StdPath::display);
    CommandItem::new()
        .label(match folder {
            Some(folder) => format!("{name}  ·  {folder}"),
            None => name.into_owned(),
        })
        .keywords([path.display().to_string()])
        .icon(IconName::FileText)
        .action(Box::new(QuickOpenPick))
}

impl Mdpeek {
    pub fn new(window: &mut Window, cx: &mut Context<Self>, initial_paths: &[PathBuf]) -> Self {
        window.zoom_window();
        let session = load_session();
        let mut this = Self {
            space: LiveSpace::default(),
            active_space: session.active_space.min(session.other_spaces.len()),
            other_spaces: session
                .other_spaces
                .into_iter()
                .map(OtherSpace::Saved)
                .collect(),
            tab_scroll: ScrollHandle::new(),
            tab_layout: None,
            visible_pdf: None,
            visible_drawing: None,
            pinned_paths: unique_existing_files(session.pinned_paths).collect(),
            welcome_pins: false,
            recent_paths: recent_files(
                session
                    .recent_paths
                    .iter()
                    .chain(session.space.open_paths.iter().rev())
                    .cloned(),
            ),
            restoring: true,
            tree_state: cx.new(|cx| TreeState::new(cx)),
            status_message: None,
            quick_open: cx.new(|cx| CommandState::new(window, cx)),
            workspace_search: cx.new(|cx| CommandState::new(window, cx)),
            command_palette: cx.new(|cx| CommandState::new(window, cx)),
            snippet_picker: cx.new(|cx| CommandState::new(window, cx)),
            version_picker: cx.new(|cx| CommandState::new(window, cx)),
            templates_picker: cx.new(|cx| CommandState::new(window, cx)),
            search_results: Vec::new(),
            focus_session: None,
            settings: load_settings(),
            update_checking: false,
            ready_update: None,
            quitting: false,
            focus_handle: cx.focus_handle(),
        };
        let mode = if session.dark_mode {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        apply_theme(mode, cx);
        this.restore_space(session.space, window, cx);
        this.refresh_space(window, cx);
        this.restoring = false;
        for path in initial_paths {
            if path.is_dir() {
                this.open_folder(path.clone(), cx);
            } else {
                this.open_path(path.clone(), window, cx);
            }
        }
        let owner = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            if let Some(owner) = owner.upgrade() {
                return owner.update(cx, |this, cx| this.request_quit(window, cx));
            }
            true
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(2))
                    .await;
                if this
                    .update_in(cx, |this, window, cx| {
                        this.reload_externally_changed(window, cx)
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        if this.settings.auto_update {
            this.check_for_updates(false, cx);
        }
        this
    }

    pub fn view(window: &mut Window, cx: &mut App, initial_paths: &[PathBuf]) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx, initial_paths))
    }

    fn persist(&self, cx: &App) {
        if self.restoring {
            return;
        }
        let mut space = self.space.snapshot(cx);
        // A temporary reading or writing view should never replace the saved tab layout.
        if let Some(session) = self.focus_session
            && let Some(document) = self.active_document()
            && let Some(path) = &document.read(cx).path
            && let Some(position) = space
                .document_positions
                .get_mut(&crate::settings::document_position_key(path))
        {
            position.mode = session.previous;
        }
        let state = SessionState {
            space,
            other_spaces: self
                .other_spaces
                .iter()
                .map(|space| space.snapshot(cx))
                .collect(),
            active_space: self.active_space,
            pinned_paths: self.pinned_paths.clone(),
            recent_paths: self.recent_paths.clone(),
            dark_mode: cx.theme().is_dark(),
        };
        if let Err(error) = save_session(&state) {
            eprintln!("could not save mdpeek session: {error}");
        }
    }

    fn dirty_documents(&self, cx: &App) -> Vec<Entity<DocumentView>> {
        self.open_documents()
            .filter(|document| document.read(cx).is_dirty())
            .cloned()
            .collect()
    }

    fn open_documents(&self) -> impl Iterator<Item = &Entity<DocumentView>> {
        self.space
            .documents
            .iter()
            .chain(self.other_spaces.iter().flat_map(OtherSpace::documents))
    }

    fn request_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.quitting {
            return true;
        }
        let dirty = self.dirty_documents(cx);
        if dirty.is_empty() {
            self.persist(cx);
            return true;
        }
        self.confirm_quit_with_dirty(dirty, window, cx);
        false
    }

    fn quit_requested(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dirty_documents(cx).is_empty() {
            self.persist(cx);
            cx.quit();
            return;
        }
        let dirty = self.dirty_documents(cx);
        self.confirm_quit_with_dirty(dirty, window, cx);
    }

    fn confirm_quit_with_dirty(
        &mut self,
        dirty: Vec<Entity<DocumentView>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = dirty.len();
        let untitled = dirty
            .iter()
            .filter(|document| document.read(cx).path.is_none())
            .count();
        let annotated_pdfs = dirty
            .iter()
            .filter(|document| document.read(cx).kind == DocumentKind::Pdf)
            .count();
        let mut message = format!(
            "{count} document{} ha{} unsaved changes.",
            if count == 1 { "" } else { "s" },
            if count == 1 { "s" } else { "ve" },
        );
        if untitled > 0 {
            message.push_str(&format!(
                " {untitled} untitled document{} cannot be saved automatically.",
                if untitled == 1 { "" } else { "s" },
            ));
        }
        if annotated_pdfs > 0 {
            message.push_str(" Use Save copy on each edited PDF before quitting.");
        }
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let save_owner = owner.clone();
            let discard_owner = owner.clone();
            let message = message.clone();
            dialog
                .title("Unsaved changes")
                .centered()
                .w(px(460.))
                .content(move |content, _, _cx| {
                    content.child(div().text_sm().child(message.clone()))
                })
                .footer(
                    DialogFooter::new()
                        .flex_wrap()
                        .child(
                            Button::new("quit-cancel")
                                .outline()
                                .label("Cancel")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("quit-discard")
                                .outline()
                                .label("Quit without saving")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = discard_owner.update(cx, |this, cx| {
                                        this.quitting = true;
                                        this.persist(cx);
                                        cx.quit();
                                    });
                                }),
                        )
                        .child(
                            Button::new("quit-save-all")
                                .primary()
                                .disabled(untitled > 0 || annotated_pdfs > 0)
                                .label("Save all & quit")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = save_owner.update(cx, |this, cx| {
                                        this.save_all_and_quit(cx);
                                    });
                                }),
                        ),
                )
        });
    }

    fn save_all_and_quit(&mut self, cx: &mut Context<Self>) {
        let dirty = self.dirty_documents(cx);
        let mut paths = HashSet::new();
        let mut files = HashSet::new();
        for document in &dirty {
            if let Some(path) = document.read(cx).path.as_ref()
                && (!paths.insert(file_identity(path))
                    || same_file::Handle::from_path(path).is_ok_and(|file| !files.insert(file)))
            {
                self.set_status(
                    format!(
                        "Resolve unsaved edits to {} in each Space before quitting",
                        path.display()
                    ),
                    cx,
                );
                return;
            }
        }
        let mut failed = false;
        for document in dirty {
            let Some(path) = document.read(cx).path.clone() else {
                continue;
            };
            if let Err(error) = document.update(cx, |document, cx| document.save(path.clone(), cx))
            {
                failed = true;
                self.set_status(
                    format!("Quit cancelled. Could not save {}: {error}", path.display()),
                    cx,
                );
            }
        }
        if failed {
            return;
        }
        self.quitting = true;
        self.persist(cx);
        cx.quit();
    }

    fn active_document(&self) -> Option<Entity<DocumentView>> {
        self.space.documents.get(self.space.active).cloned()
    }

    fn remember_path(&mut self, path: PathBuf) {
        self.recent_paths =
            recent_files(std::iter::once(path).chain(std::mem::take(&mut self.recent_paths)));
    }

    fn document_index(&self, identity: &StdPath, cx: &App) -> Option<usize> {
        self.space.documents.iter().position(|document| {
            document
                .read(cx)
                .path
                .as_deref()
                .is_some_and(|path| file_identity(path) == identity)
        })
    }

    pub(crate) fn focus_active(&self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = self
            .active_document()
            .and_then(|document| document.read(cx).editor_focus(cx))
            .unwrap_or_else(|| self.focus_handle.clone());
        window.defer(cx, move |window, cx| focus.focus(window, cx));
    }

    fn sync_explorer_selection(&self, cx: &mut Context<Self>) {
        let id = self.space.root_dir.as_deref().and_then(|root| {
            let document = self.active_document()?;
            let path = document.read(cx).path.as_deref()?;
            path.starts_with(root)
                .then(|| SharedString::from(file_tree_id(root, path)))
        });
        self.tree_state.update(cx, |tree, cx| {
            let index = id.as_ref().and_then(|id| tree.index_of(id));
            if tree.selected_index() != index {
                tree.set_selected_index(index, cx);
            }
        });
    }

    fn add_document(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let owner = cx.weak_entity();
        let settings = self.settings.clone();
        document.update(cx, |document, cx| {
            document.set_owner(owner);
            document.apply_editor_settings(&settings, window, cx);
        });
        cx.observe(&document, |_, _, cx| cx.notify()).detach();
        self.restore_view(cx);
        self.space.documents.push(document);
        self.space.active = self.space.documents.len() - 1;
    }

    pub(crate) fn copy_file_path(&mut self, cx: &mut Context<Self>) {
        let path = self
            .active_document()
            .and_then(|document| document.read(cx).path.clone());
        let Some(path) = path else {
            self.set_status("Save or open a file before copying its path", cx);
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(
            path.to_string_lossy().into_owned(),
        ));
        self.set_status("File path copied", cx);
    }

    pub(crate) fn set_status(&mut self, message: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.status_message = Some(message.into());
        cx.notify();
    }

    fn clear_status(&mut self, cx: &mut Context<Self>) {
        self.status_message = None;
        cx.notify();
    }

    fn new_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_file(DocumentKind::Markdown, window, cx);
    }

    fn new_file(&mut self, kind: DocumentKind, window: &mut Window, cx: &mut Context<Self>) {
        let document = cx.new(|cx| DocumentView::untitled_with(kind, String::new(), window, cx));
        self.add_document(document, window, cx);
        self.sync_explorer_selection(cx);
        self.focus_active(window, cx);
        self.clear_status(cx);
    }

    fn new_drawing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = self
            .space
            .root_dir
            .clone()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let receiver = cx.prompt_for_new_path(&start, Some("Drawing.excalidraw"));
        cx.spawn_in(window, async move |this, window| {
            let Some(mut path) = receiver.await.ok().into_iter().flatten().flatten().next() else {
                return;
            };
            if path.extension().is_none() {
                path.set_extension("excalidraw");
            }
            let result = crate::drawing::create(&path);
            _ = this.update_in(window, |this, window, cx| match result {
                Ok(()) => {
                    if let Some(root) = &this.space.root_dir
                        && path.starts_with(root)
                    {
                        let items = build_file_items(root);
                        this.tree_state
                            .update(cx, |tree, cx| tree.set_items(items, cx));
                    }
                    this.open_path(path, window, cx);
                }
                Err(err) => this.set_status(format!("Could not create drawing. {err}"), cx),
            });
        })
        .detach();
    }

    fn open_file_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(
                "Open documents, spreadsheets, images, PDFs or Excalidraw drawings".into(),
            ),
        });

        cx.spawn_in(window, async move |this, window| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            _ = this.update_in(window, |this, window, cx| {
                for path in paths {
                    this.open_path(path, window, cx);
                }
            });
        })
        .detach();
    }

    fn open_folder_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open a folder".into()),
        });

        cx.spawn_in(window, async move |this, window| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            _ = this.update_in(window, |this, _, cx| {
                this.open_folder(path, cx);
            });
        })
        .detach();
    }

    fn open_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let path = std::path::absolute(&path).unwrap_or(path);
        let items = build_file_items(&path);
        self.tree_state.update(cx, |tree, cx| {
            tree.set_items(items, cx);
        });
        self.space.root_dir = Some(path.clone());
        self.sync_explorer_selection(cx);
        self.space.sidebar_visible = true;
        self.set_status(format!("Opened {}", path.display()), cx);
        self.persist(cx);
    }

    pub fn open_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.open_path_with_history(path, true, window, cx);
    }

    fn open_path_with_history(
        &mut self,
        path: PathBuf,
        record: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if let Some(index) = self.document_index(&file_identity(&path), cx) {
            let switched_tabs = self.space.active != index;
            if switched_tabs {
                self.restore_view(cx);
            }
            self.space.active = index;
            if record && switched_tabs {
                self.record_navigation(path.clone());
            }
        } else {
            match read_document(&path) {
                Ok(source) => {
                    let document =
                        cx.new(|cx| DocumentView::new(Some(path.clone()), source, window, cx));
                    self.add_document(document, window, cx);
                    if record {
                        self.record_navigation(path.clone());
                    }
                }
                Err(error) => {
                    self.set_status(format!("Could not open {}: {error}", path.display()), cx);
                    return;
                }
            }
        }
        if !self.restoring {
            self.remember_path(path);
            self.sync_explorer_selection(cx);
            self.persist(cx);
            self.focus_active(window, cx);
        }
        self.clear_status(cx);
    }

    fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.space.documents.get(index).cloned() else {
            return;
        };
        if document.read(cx).is_dirty() {
            self.confirm_close_document(document, window, cx);
            return;
        }
        self.close_document_entity(document, window, cx);
    }

    fn zoom_active(&mut self, operation: ZoomOperation, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        let delta = match operation {
            ZoomOperation::In => Some(0.25),
            ZoomOperation::Out => Some(-0.25),
            ZoomOperation::Reset => None,
        };
        document.update(cx, |document, cx| document.change_zoom(delta, cx));
    }

    fn record_navigation(&mut self, path: PathBuf) {
        if self
            .space
            .navigation_history
            .get(self.space.navigation_index)
            == Some(&path)
        {
            return;
        }
        self.space
            .navigation_history
            .truncate(self.space.navigation_index + 1);
        self.space.navigation_history.push(path);
        self.space.navigation_index = self.space.navigation_history.len() - 1;
    }

    fn navigate_history(&mut self, backward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let next_index = if backward {
            self.space.navigation_index.checked_sub(1)
        } else {
            (self.space.navigation_index + 1 < self.space.navigation_history.len())
                .then_some(self.space.navigation_index + 1)
        };
        let Some(next_index) = next_index else {
            self.set_status(
                if backward {
                    "No earlier document"
                } else {
                    "No later document"
                },
                cx,
            );
            return;
        };
        let Some(path) = self.space.navigation_history.get(next_index).cloned() else {
            return;
        };
        self.space.navigation_index = next_index;
        self.open_path_with_history(path, false, window, cx);
    }

    fn close_other_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut skipped = 0;
        for index in (0..self.space.documents.len()).rev() {
            if index == self.space.active {
                continue;
            }
            if self.space.documents[index].read(cx).is_dirty() {
                skipped += 1;
                continue;
            }
            self.close_tab(index, window, cx);
        }
        if skipped > 0 {
            self.set_status(format!("Kept {skipped} modified tab(s) open"), cx);
        }
    }

    fn close_tabs_to_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut skipped = 0;
        for index in ((self.space.active + 1)..self.space.documents.len()).rev() {
            if self.space.documents[index].read(cx).is_dirty() {
                skipped += 1;
                continue;
            }
            self.close_tab(index, window, cx);
        }
        if skipped > 0 {
            self.set_status(format!("Kept {skipped} modified tab(s) open"), cx);
        }
    }

    fn close_all_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut skipped = 0;
        for index in (0..self.space.documents.len()).rev() {
            if self.space.documents[index].read(cx).is_dirty() {
                skipped += 1;
                continue;
            }
            self.close_tab(index, window, cx);
        }
        if skipped > 0 {
            self.set_status(format!("Kept {skipped} modified tab(s) open"), cx);
        }
    }

    fn close_active_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tab(self.space.active, window, cx);
    }

    fn close_document_entity(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self
            .space
            .documents
            .iter()
            .position(|entry| *entry == document)
        else {
            return;
        };
        if self.space.active == index {
            self.focus_session = None;
        }
        self.space.documents.remove(index);
        if let Some(path) = document.read(cx).path.clone() {
            self.space.closed_paths.push(path);
        }
        if self.space.active > index {
            self.space.active -= 1;
        }
        self.space.active = self
            .space
            .active
            .min(self.space.documents.len().saturating_sub(1));
        self.sync_explorer_selection(cx);
        self.persist(cx);
        self.focus_active(window, cx);
        self.clear_status(cx);
    }

    fn confirm_close_document(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = document.read(cx).title().to_string();
        let is_pdf = document.read(cx).kind == DocumentKind::Pdf;
        let message = if is_pdf {
            format!("Save an annotated copy of {title} before closing?")
        } else {
            format!("Save changes to {title} before closing?")
        };
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let save_owner = owner.clone();
            let discard_owner = owner.clone();
            let save_document = document.clone();
            let discard_document = document.clone();
            let message = message.clone();
            dialog
                .title("Unsaved changes")
                .centered()
                .w(px(440.))
                .content(move |content, _, _cx| {
                    content.child(div().text_sm().child(message.clone()))
                })
                .footer(
                    DialogFooter::new()
                        .flex_wrap()
                        .child(
                            Button::new("close-cancel")
                                .outline()
                                .label("Cancel")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("close-discard")
                                .outline()
                                .label("Don't save")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = discard_owner.update(cx, |this, cx| {
                                        this.close_document_entity(
                                            discard_document.clone(),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        )
                        .child(
                            Button::new("close-save")
                                .primary()
                                .label(if is_pdf { "Save copy" } else { "Save" })
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = save_owner.update(cx, |this, cx| {
                                        this.save_and_close_document(
                                            save_document.clone(),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        ),
                )
        });
    }

    fn save_and_close_document(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.save_pdf_copy(&document, true, window, cx) {
            return;
        }
        let path = document.read(cx).path.clone();
        let Some(path) = path else {
            self.save_document_as(document, window, cx, true);
            return;
        };
        match document.update(cx, |document, cx| document.save(path.clone(), cx)) {
            Ok(()) => {
                self.close_document_entity(document, window, cx);
            }
            Err(error) => {
                self.set_status(format!("Could not save {}: {error}", path.display()), cx);
            }
        }
    }

    fn reopen_closed_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.space.closed_paths.pop() else {
            self.set_status("No closed tab to reopen", cx);
            return;
        };
        self.open_path(path, window, cx);
    }

    fn save_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if document.read(cx).kind == DocumentKind::Xlsx {
            self.set_status("XLSX workbooks are read-only", cx);
            return;
        }
        if self.save_pdf_copy(&document, false, window, cx)
            || !document.read(cx).kind.is_text_editable()
        {
            return;
        }
        let path = document.read(cx).path.clone();
        if let Some(path) = path {
            match document.update(cx, |document, cx| document.save(path.clone(), cx)) {
                Ok(()) => {
                    self.set_status(format!("Saved {}", path.display()), cx);
                }
                Err(error) => {
                    self.set_status(format!("Could not save {}: {error}", path.display()), cx);
                }
            }
        } else {
            self.save_active_as(window, cx);
        }
    }

    fn save_active_as(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(document) = self.active_document() {
            self.save_document_as(document, window, cx, false);
        }
    }

    fn save_document_as(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
        close_after: bool,
    ) {
        if document.read(cx).kind == DocumentKind::Xlsx {
            self.set_status("XLSX workbooks are read-only", cx);
            return;
        }
        if self.save_pdf_copy(&document, close_after, window, cx)
            || !document.read(cx).kind.is_text_editable()
        {
            return;
        }
        let title = document.read(cx).title().to_string();
        let start_dir = document
            .read(cx)
            .path
            .as_ref()
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);
        let receiver = cx.prompt_for_new_path(&start_dir, Some(title.as_str()));

        cx.spawn_in(window, async move |this, window| {
            let Some(path) = receiver.await.ok().into_iter().flatten().flatten().next() else {
                return;
            };

            _ = this.update_in(window, |this, window, cx| {
                this.finish_save_as(document, path, close_after, window, cx);
            });
        })
        .detach();
    }

    fn finish_save_as(
        &mut self,
        document: Entity<DocumentView>,
        path: PathBuf,
        close_after: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = std::path::absolute(&path).unwrap_or(path);
        match document.update(cx, |document, cx| document.save(path.clone(), cx)) {
            Ok(()) => {
                self.record_navigation(path.clone());
                self.remember_path(path.clone());
                if close_after {
                    self.close_document_entity(document, window, cx);
                    return;
                }
                self.sync_explorer_selection(cx);
                self.persist(cx);
                self.set_status(format!("Saved {}", path.display()), cx);
            }
            Err(error) => {
                self.set_status(format!("Could not save {}: {error}", path.display()), cx);
            }
        }
    }

    fn reload_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if document.read(cx).path.is_none() {
            self.set_status("Save the document before reloading", cx);
        } else if document.read(cx).is_dirty() {
            self.confirm_reload_document(document, window, cx);
        } else {
            self.reload_document(document, false, window, cx);
        }
    }

    fn confirm_reload_document(
        &mut self,
        document: Entity<DocumentView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let message = format!(
            "Reload {} and discard its unsaved changes?",
            document.read(cx).title()
        );
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            let document = document.clone();
            let message = message.clone();
            dialog
                .title("Unsaved changes")
                .centered()
                .w(px(440.))
                .content(move |content, _, _| content.child(div().text_sm().child(message.clone())))
                .footer(
                    DialogFooter::new()
                        .flex_wrap()
                        .child(
                            Button::new("reload-cancel")
                                .outline()
                                .label("Cancel")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                }),
                        )
                        .child(
                            Button::new("reload-discard")
                                .primary()
                                .label("Discard and reload")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = owner.update(cx, |this, cx| {
                                        if this.space.documents.contains(&document) {
                                            this.reload_document(
                                                document.clone(),
                                                true,
                                                window,
                                                cx,
                                            );
                                        }
                                    });
                                }),
                        ),
                )
        });
    }

    fn reload_document(
        &mut self,
        document: Entity<DocumentView>,
        discard_changes: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let result = document.update(cx, |document, cx| {
            document.reload_from_disk(discard_changes, window, cx)
        });
        match result {
            Ok(()) => self.set_status("Reloaded from disk", cx),
            Err(error) => self.set_status(format!("Could not reload: {error}"), cx),
        }
    }

    fn copy_active_html(&mut self, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let (title, content) = document.read_with(cx, |document, cx| {
            (document.title().to_string(), document.value(cx))
        });
        cx.write_to_clipboard(ClipboardItem::new_string(markdown_to_html_document(
            &title, &content,
        )));
        self.set_status("Copied rendered HTML", cx);
    }

    fn copy_active_plain_text(&mut self, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let content = document.read_with(cx, |document, cx| document.value(cx));
        cx.write_to_clipboard(ClipboardItem::new_string(markdown_to_plain_text(&content)));
        self.set_status("Copied plain text", cx);
    }

    fn open_active_in_browser(&mut self, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let (title, content, base_href) = document.read_with(cx, |document, cx| {
            (
                document.title().to_string(),
                document.value(cx),
                document
                    .path
                    .as_ref()
                    .and_then(|path| path.parent())
                    .map(file_uri_for_directory),
            )
        });
        let html = markdown_to_html_document_with_base(&title, &content, base_href.as_deref());
        match write_browser_preview(&html) {
            Ok(path) => {
                cx.open_url(&format!("file://{}", path.display()));
                self.set_status("Opened rendered document in browser", cx);
            }
            Err(error) => self.set_status(format!("Could not open in browser: {error}"), cx),
        }
    }

    fn save_pdf_copy(
        &mut self,
        document: &Entity<DocumentView>,
        close_after: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(pdf) = document.read(cx).pdf() else {
            return false;
        };
        let after = close_after.then(|| {
            let owner = cx.weak_entity();
            let document = document.clone();
            Box::new(move |window: &mut Window, cx: &mut App| {
                _ = owner.update(cx, |this, cx| {
                    this.close_document_entity(document, window, cx)
                });
            }) as Box<dyn FnOnce(&mut Window, &mut App)>
        });
        pdf.update(cx, |pdf, cx| pdf.save_copy(window, cx, after));
        true
    }

    fn export_active_html(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let title = document.read(cx).title().to_string();
        let content = document.read(cx).value(cx);
        let start_dir = document
            .read(cx)
            .path
            .as_ref()
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);
        let file_name = format!("{}.html", title.trim_end_matches(".md"));
        let receiver = cx.prompt_for_new_path(&start_dir, Some(file_name.as_str()));

        cx.spawn_in(window, async move |this, window| {
            let Some(path) = receiver.await.ok().into_iter().flatten().flatten().next() else {
                return;
            };
            let html = markdown_to_html_document(&title, &content);
            let result = std::fs::write(&path, html);
            _ = this.update_in(window, |this, _, cx| match result {
                Ok(()) => this.set_status(format!("Exported {}", path.display()), cx),
                Err(error) => this.set_status(format!("Could not export HTML: {error}"), cx),
            });
        })
        .detach();
    }

    fn export_active_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let title = document.read(cx).title().to_string();
        let content = document.read(cx).value(cx);
        let start_dir = document
            .read(cx)
            .path
            .as_ref()
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);
        let file_name = format!("{}.txt", title.trim_end_matches(".md"));
        let receiver = cx.prompt_for_new_path(&start_dir, Some(file_name.as_str()));

        cx.spawn_in(window, async move |this, window| {
            let Some(path) = receiver.await.ok().into_iter().flatten().flatten().next() else {
                return;
            };
            let text = markdown_to_plain_text(&content);
            let result = std::fs::write(&path, text);
            _ = this.update_in(window, |this, _, cx| match result {
                Ok(()) => this.set_status(format!("Exported {}", path.display()), cx),
                Err(error) => this.set_status(format!("Could not export text: {error}"), cx),
            });
        })
        .detach();
    }

    fn export_active_pdf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            return;
        };
        if self.save_pdf_copy(&document, false, window, cx) {
            return;
        }
        if !self.can_export_text(document.read(cx).kind, cx) {
            return;
        }
        let title = document.read(cx).title().to_string();
        let content = document.read(cx).value(cx);
        let start_dir = document
            .read(cx)
            .path
            .as_ref()
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);
        let file_name = format!("{}.pdf", title.trim_end_matches(".md"));
        let receiver = cx.prompt_for_new_path(&start_dir, Some(file_name.as_str()));

        cx.spawn_in(window, async move |this, window| {
            let Some(path) = receiver.await.ok().into_iter().flatten().flatten().next() else {
                return;
            };
            let pdf = markdown_to_pdf(&title, &content);
            let result = std::fs::write(&path, pdf);
            _ = this.update_in(window, |this, _, cx| match result {
                Ok(()) => this.set_status(format!("Exported {}", path.display()), cx),
                Err(error) => this.set_status(format!("Could not export PDF: {error}"), cx),
            });
        })
        .detach();
    }

    fn can_export_text(&mut self, kind: DocumentKind, cx: &mut Context<Self>) -> bool {
        if kind.is_text_editable() {
            return true;
        }
        let message = if kind == DocumentKind::Pdf {
            "Use Save copy to export an annotated PDF"
        } else {
            "Open a text document to copy or export its contents"
        };
        self.set_status(message, cx);
        false
    }

    fn record_tab_navigation(&mut self, index: usize, cx: &App) {
        if let Some(path) = self
            .space
            .documents
            .get(index)
            .and_then(|document| document.read(cx).path.clone())
        {
            self.record_navigation(path);
        }
    }

    fn select_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index < self.space.documents.len() {
            if self.space.active != index {
                self.restore_view(cx);
            }
            self.space.active = index;
            self.record_tab_navigation(index, cx);
            self.sync_explorer_selection(cx);
            self.focus_active(window, cx);
            self.persist(cx);
            self.clear_status(cx);
        }
    }

    fn step_tab(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.space.documents.is_empty() {
            let len = self.space.documents.len() as isize;
            let index = ((self.space.active as isize + delta).rem_euclid(len)) as usize;
            self.select_tab(index, window, cx);
        }
    }

    fn toggle_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(document) = self.active_document() {
            if self.distraction_free() && document.read(cx).kind == DocumentKind::Markdown {
                self.toggle_distraction_free(
                    document.read(cx).mode().next_for_edit_toggle(),
                    window,
                    cx,
                );
                return;
            }
            document.update(cx, |document, cx| document.toggle_edit(cx));
            self.focus_active(window, cx);
        }
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.space.sidebar_visible = !self.space.sidebar_visible;
        self.persist(cx);
        cx.notify();
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let next = if cx.theme().is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        apply_theme(next, cx);
        self.persist(cx);
        cx.notify();
    }

    fn reload_externally_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.autosave_dirty_documents(cx);
        for document in self.space.documents.clone() {
            let (path, dirty, changed) = document.read_with(cx, |document, _| {
                (
                    document.path.clone(),
                    document.is_dirty(),
                    document.externally_changed(),
                )
            });
            if !changed {
                continue;
            }
            if dirty {
                if let Some(path) = path {
                    self.set_status(
                        format!(
                            "{} changed on disk; save or reload carefully",
                            path.display()
                        ),
                        cx,
                    );
                }
                continue;
            }
            if document
                .update(cx, |document, cx| {
                    document.reload_from_disk(false, window, cx)
                })
                .is_ok()
            {
                self.set_status("Reloaded file changed on disk", cx);
            }
        }
    }

    fn autosave_dirty_documents(&mut self, cx: &mut Context<Self>) {
        if !self.settings.autosave {
            return;
        }
        for document in self.space.documents.clone() {
            let Some(path) = document.read_with(cx, |document, _| {
                (document.is_dirty()
                    && document.kind.is_text_editable()
                    && !document.externally_changed())
                .then(|| document.path.clone())
                .flatten()
            }) else {
                continue;
            };
            if let Err(error) =
                document.update(cx, |document, cx| document.save_automatic(path.clone(), cx))
            {
                self.set_status(
                    format!("Autosave failed for {}: {error}", path.display()),
                    cx,
                );
            }
        }
    }

    fn toggle_setting(
        &mut self,
        setting: SettingsToggle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match setting {
            SettingsToggle::LineNumbers => {
                self.settings.editor_line_numbers = !self.settings.editor_line_numbers;
            }
            SettingsToggle::WordWrap => {
                self.settings.editor_word_wrap = !self.settings.editor_word_wrap;
            }
            SettingsToggle::Autosave => {
                self.settings.autosave = !self.settings.autosave;
            }
            SettingsToggle::AutoUpdate => {
                self.settings.auto_update = !self.settings.auto_update;
            }
            SettingsToggle::Typewriter => {
                self.settings.typewriter_mode = !self.settings.typewriter_mode;
            }
            SettingsToggle::VersionHistory => {
                self.settings.version_history = !self.settings.version_history;
            }
            SettingsToggle::PageWidth(width) => {
                self.settings.page_width = width;
            }
        }
        if matches!(
            setting,
            SettingsToggle::LineNumbers
                | SettingsToggle::WordWrap
                | SettingsToggle::Typewriter
                | SettingsToggle::VersionHistory
                | SettingsToggle::PageWidth(_)
        ) {
            let documents = self.open_documents().cloned().collect::<Vec<_>>();
            for document in documents {
                document.update(cx, |document, cx| {
                    document.apply_editor_settings(&self.settings, window, cx);
                });
            }
        }
        match save_settings(&self.settings) {
            Ok(()) if matches!(setting, SettingsToggle::PageWidth(_)) => self.clear_status(cx),
            Ok(()) => self.set_status("Settings saved", cx),
            Err(error) => self.set_status(format!("Could not save settings: {error}"), cx),
        }
        if matches!(setting, SettingsToggle::AutoUpdate) && self.settings.auto_update {
            self.check_for_updates(false, cx);
        }
        cx.refresh_windows();
    }

    fn toggle_typewriter_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_setting(SettingsToggle::Typewriter, window, cx);
        let state = if self.settings.typewriter_mode {
            "on"
        } else {
            "off"
        };
        self.set_status(format!("Typewriter scrolling {state}"), cx);
    }

    fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.update_checking || self.ready_update.is_some() || !crate::updater::supported() {
            return;
        }
        self.update_checking = true;
        if manual {
            self.set_status("Checking for updates…", cx);
        }
        cx.refresh_windows();
        let check = cx
            .background_executor()
            .spawn(async { crate::updater::prepare() });
        cx.spawn(async move |owner, cx| {
            let result = check.await;
            let notification_owner = owner.clone();
            _ = owner.update_in(cx, move |app, window, cx| {
                app.update_checking = false;
                if !manual && !app.settings.auto_update {
                    cx.refresh_windows();
                    return;
                }
                match result {
                    Ok(Some(update)) => {
                        let version = update.version.clone();
                        app.set_status(format!("Mdpeek {version} is ready to install"), cx);
                        app.ready_update = Some(update);
                        let owner = notification_owner.clone();
                        window.push_notification(
                            Notification::info(format!(
                                "Mdpeek {version} has been downloaded and verified."
                            ))
                            .title("Update ready")
                            .id::<UpdateReadyNotification>()
                            .action(move |_, _, notification_cx| {
                                let owner = owner.clone();
                                let notification = notification_cx.weak_entity();
                                Button::new("install-ready-update")
                                    .primary()
                                    .label("Install")
                                    .on_click(move |_, window, cx| {
                                        _ = notification.update(cx, |notification, cx| {
                                            notification.dismiss(window, cx)
                                        });
                                        _ = owner.update(cx, |app, cx| {
                                            app.open_update_dialog(window, cx)
                                        });
                                    })
                            }),
                            cx,
                        );
                    }
                    Ok(None) if manual => app.set_status("Mdpeek is up to date", cx),
                    Err(error) if manual => {
                        app.set_status(format!("Could not check for updates: {error}"), cx)
                    }
                    _ => {}
                }
                cx.refresh_windows();
            });
        })
        .detach();
    }

    fn install_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty_documents(cx).is_empty() {
            self.set_status("Save or close modified documents before updating", cx);
            return;
        }
        let Some(update) = self.ready_update.as_mut() else {
            return;
        };
        window.close_dialog(cx);
        match update.launch() {
            Ok(()) => {
                self.persist(cx);
                self.quitting = true;
                cx.quit();
            }
            Err(error) => {
                self.set_status(format!("Could not start the update: {error}"), cx);
                cx.refresh_windows();
            }
        }
    }

    fn open_update_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(version) = self
            .ready_update
            .as_ref()
            .map(|update| update.version.clone())
        else {
            self.set_status("No downloaded update is ready", cx);
            return;
        };
        let dirty = self.dirty_documents(cx).len();
        let message = if dirty == 0 {
            format!(
                "Mdpeek {version} has been downloaded and verified. The app will close, install the update, and reopen."
            )
        } else {
            format!(
                "Mdpeek {version} has been downloaded and verified. Save or close {dirty} modified document{} before installing.",
                if dirty == 1 { "" } else { "s" }
            )
        };
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            let message = message.clone();
            let version = version.clone();
            dialog
                .title("Update ready")
                .w(px(460.))
                .content(move |content, _, _cx| {
                    let install_owner = owner.clone();
                    content.child(
                        v_flex()
                            .w_full()
                            .gap_3()
                            .p_4()
                            .child(div().text_sm().child(message.clone()))
                            .child(
                                h_flex()
                                    .w_full()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("update-later")
                                            .outline()
                                            .label("Later")
                                            .on_click(move |_, window, cx| {
                                                window.close_dialog(cx);
                                            }),
                                    )
                                    .child(
                                        Button::new("update-install")
                                            .primary()
                                            .disabled(dirty > 0)
                                            .label(format!("Install {version} and restart"))
                                            .on_click(move |_, window, cx| {
                                                window.close_dialog(cx);
                                                _ = install_owner.update(cx, |app, cx| {
                                                    app.install_update(window, cx)
                                                });
                                            }),
                                    ),
                            ),
                    )
                })
        });
    }

    fn open_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.weak_entity();
        let current_settings = self.settings.clone();
        window.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            let current_settings = current_settings.clone();
            dialog
                .title("Settings")
                .w(px(560.))
                .content(move |content, _window, cx| {
                    let app = owner.upgrade();
                    let app = app.as_ref().map(|app| app.read(cx));
                    let current_settings =
                        app.map_or_else(|| current_settings.clone(), |app| app.settings.clone());
                    let update_version = app.and_then(|app| {
                        app.ready_update
                            .as_ref()
                            .map(|update| update.version.clone())
                    });
                    let update_checking = app.is_some_and(|app| app.update_checking);
                    let line_owner = owner.clone();
                    let wrap_owner = owner.clone();
                    let autosave_owner = owner.clone();
                    let typewriter_owner = owner.clone();
                    let history_owner = owner.clone();
                    let theme_owner = owner.clone();
                    let page_owner = owner.clone();
                    let auto_owner = owner.clone();
                    let update_owner = owner.clone();
                    content.child(
                        v_flex()
                            .w_full()
                            .gap_4()
                            .p_4()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().font_bold().child("Editor"))
                                    .child(
                                        Checkbox::new("settings-line-numbers")
                                            .label("Show line numbers")
                                            .checked(current_settings.editor_line_numbers)
                                            .on_click(move |_, window, cx| {
                                                _ = line_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::LineNumbers,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    )
                                    .child(
                                        Checkbox::new("settings-word-wrap")
                                            .label("Wrap long lines")
                                            .checked(current_settings.editor_word_wrap)
                                            .on_click(move |_, window, cx| {
                                                _ = wrap_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::WordWrap,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    )
                                    .child(
                                        Checkbox::new("settings-autosave")
                                            .label("Autosave saved documents")
                                            .checked(current_settings.autosave)
                                            .on_click(move |_, window, cx| {
                                                _ = autosave_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::Autosave,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    )
                                    .child(
                                        Checkbox::new("settings-typewriter")
                                            .label("Typewriter scrolling while writing")
                                            .checked(current_settings.typewriter_mode)
                                            .on_click(move |_, window, cx| {
                                                _ = typewriter_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::Typewriter,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    )
                                    .child(
                                        Checkbox::new("settings-version-history")
                                            .label("Keep local Markdown version history")
                                            .checked(current_settings.version_history)
                                            .on_click(move |_, window, cx| {
                                                _ = history_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::VersionHistory,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .gap_2()
                                    .child(div().text_sm().font_bold().child("Appearance"))
                                    .child(
                                        Button::new("settings-theme")
                                            .label(if cx.theme().is_dark() {
                                                "Use light theme"
                                            } else {
                                                "Use dark theme"
                                            })
                                            .on_click(move |_, _, cx| {
                                                _ = theme_owner
                                                    .update(cx, |this, cx| this.toggle_theme(cx));
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("Markdown page width"),
                                    )
                                    .child(h_flex().gap_2().children(PageWidth::ALL.map(
                                        |width| {
                                            let page_owner = page_owner.clone();
                                            let active = current_settings.page_width == width;
                                            let button = Button::new(match width {
                                                PageWidth::Standard => {
                                                    "settings-page-width-standard"
                                                }
                                                PageWidth::Wide => "settings-page-width-wide",
                                                PageWidth::Full => "settings-page-width-full",
                                            })
                                            .label(width.label());
                                            let button = if active {
                                                button.primary()
                                            } else {
                                                button.outline()
                                            };
                                            button.on_click(move |_, window, cx| {
                                                _ = page_owner.update(cx, |this, cx| {
                                                    this.toggle_setting(
                                                        SettingsToggle::PageWidth(width),
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            })
                                        },
                                    ))),
                            )
                            .when(crate::updater::supported(), |view| {
                                view.child(
                                    v_flex()
                                        .gap_2()
                                        .child(div().text_sm().font_bold().child("Updates"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(format!(
                                                    "Current version {}",
                                                    env!("CARGO_PKG_VERSION")
                                                )),
                                        )
                                        .child(
                                            Checkbox::new("settings-auto-update")
                                                .label("Download updates on startup")
                                                .checked(current_settings.auto_update)
                                                .on_click(move |_, window, cx| {
                                                    _ = auto_owner.update(cx, |app, cx| {
                                                        app.toggle_setting(
                                                            SettingsToggle::AutoUpdate,
                                                            window,
                                                            cx,
                                                        );
                                                    });
                                                }),
                                        )
                                        .child(match update_version {
                                            Some(version) => Button::new("settings-install-update")
                                                .primary()
                                                .label(format!("Install {version} and restart"))
                                                .on_click(move |_, window, cx| {
                                                    window.close_dialog(cx);
                                                    _ = update_owner.update(cx, |app, cx| {
                                                        app.open_update_dialog(window, cx)
                                                    });
                                                }),
                                            None => Button::new("settings-check-updates")
                                                .label(if update_checking {
                                                    "Checking for updates…"
                                                } else {
                                                    "Check for updates"
                                                })
                                                .disabled(update_checking)
                                                .on_click(move |_, _, cx| {
                                                    _ = update_owner.update(cx, |app, cx| {
                                                        app.check_for_updates(true, cx)
                                                    });
                                                }),
                                        }),
                                )
                            }),
                    )
                })
        });
    }

    fn open_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let command = self.command_palette.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
            command.set_selected_index(Some(Default::default()), window, cx);
        });
        let markdown = self
            .active_document()
            .is_some_and(|document| document.read(cx).kind == DocumentKind::Markdown);
        let updates_supported = crate::updater::supported();
        let update_ready = self.ready_update.is_some();
        let entries = command_palette_entries()
            .into_iter()
            .enumerate()
            .filter(|(row, _)| {
                let markdown_only = matches!(row, 14 | 51..=53 | 55);
                let update_command = matches!(row, 56 | 57);
                (markdown || !markdown_only)
                    && (!update_command || updates_supported)
                    && (*row != 57 || update_ready)
            })
            .collect::<Vec<_>>();
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            let entries = entries.clone();
            dialog
                .w(px(560.))
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_owner = owner.clone();
                    let rows = entries.iter().map(|(row, _)| *row).collect::<Vec<_>>();
                    content.child(
                        Command::new(&command)
                            .w_full()
                            .max_h(
                                (window.viewport_size().height - px(120.))
                                    .clamp(px(100.), px(350.)),
                            )
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Run a command…")
                            .items(entries.iter().map(|(_, (label, shortcut))| {
                                CommandItem::new()
                                    .label(*label)
                                    .keywords([*shortcut])
                                    .icon(IconName::Search)
                                    .action(Box::new(CommandPalettePick))
                            }))
                            .on_confirm(move |index, window, cx| {
                                let Some(&row) = rows.get(index.row) else {
                                    return;
                                };
                                let confirm_owner = confirm_owner.clone();
                                window.close_dialog(cx);
                                window.defer(cx, move |window, cx| {
                                    _ = confirm_owner.update(cx, |this, cx| {
                                        this.run_command_palette_row(row, window, cx);
                                    });
                                });
                            }),
                    )
                })
        });
    }

    fn run_command_palette_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        match row {
            0 => self.new_tab(window, cx),
            1 => self.open_file_action(window, cx),
            2 => self.open_folder_action(window, cx),
            3 => self.open_quick_open(window, cx),
            4 => self.open_workspace_search(window, cx),
            5 => self.open_snippet_picker(window, cx),
            6 => self.open_table_editor(window, cx),
            7 => self.open_workspace_replace(window, cx),
            8 => self.open_daily_note(window, cx),
            9 => self.check_links(cx),
            10 => self.save_active(window, cx),
            11 => self.save_active_as(window, cx),
            12 => self.reload_active(window, cx),
            13 => self.reopen_closed_tab(window, cx),
            14 => self.toggle_edit(window, cx),
            15 => self.toggle_sidebar(cx),
            16 => self.toggle_distraction_free(ViewMode::Preview, window, cx),
            17 => self.toggle_theme(cx),
            18 => self.export_active_html(window, cx),
            19 => self.copy_active_html(cx),
            20 => self.copy_active_plain_text(cx),
            21 => self.open_active_in_browser(cx),
            22 => self.export_active_text(window, cx),
            23 => self.export_active_pdf(window, cx),
            24 => self.open_go_to_line(window, cx),
            25 => self.apply_line_operation(EditorLineOperation::Duplicate, window, cx),
            26 => self.apply_line_operation(EditorLineOperation::MoveUp, window, cx),
            27 => self.apply_line_operation(EditorLineOperation::MoveDown, window, cx),
            28 => self.apply_line_operation(EditorLineOperation::Join, window, cx),
            29 => self.apply_text_transform(
                crate::text_transform::TransformOperation::SortAscending,
                window,
                cx,
            ),
            30 => self.apply_text_transform(
                crate::text_transform::TransformOperation::SortDescending,
                window,
                cx,
            ),
            31 => self.apply_text_transform(
                crate::text_transform::TransformOperation::Uppercase,
                window,
                cx,
            ),
            32 => self.apply_text_transform(
                crate::text_transform::TransformOperation::Lowercase,
                window,
                cx,
            ),
            33 => self.apply_text_transform(
                crate::text_transform::TransformOperation::TitleCase,
                window,
                cx,
            ),
            34 => self.apply_text_transform(
                crate::text_transform::TransformOperation::ToggleCase,
                window,
                cx,
            ),
            35 => self.apply_text_transform(
                crate::text_transform::TransformOperation::InsertToc,
                window,
                cx,
            ),
            36 => self.apply_text_transform(
                crate::text_transform::TransformOperation::InsertDate,
                window,
                cx,
            ),
            37 => self.zoom_active(ZoomOperation::In, cx),
            38 => self.zoom_active(ZoomOperation::Out, cx),
            39 => self.zoom_active(ZoomOperation::Reset, cx),
            40 => self.navigate_history(true, window, cx),
            41 => self.navigate_history(false, window, cx),
            42 => self.close_other_tabs(window, cx),
            43 => self.close_tabs_to_right(window, cx),
            44 => self.close_all_tabs(window, cx),
            45 => self.close_active_tab(window, cx),
            46 => self.open_settings(window, cx),
            47 => self.quit_requested(window, cx),
            48 => self.copy_file_path(cx),
            49 => self.toggle_terminal(window, cx),
            50 => self.edit_space_name(true, window, cx),
            51..=53 => {
                self.restore_view(cx);
                if let Some(document) = self.active_document() {
                    let mode = [ViewMode::Edit, ViewMode::Split, ViewMode::Preview][row - 51];
                    document.update(cx, |document, cx| document.set_mode(mode, cx));
                    self.focus_active(window, cx);
                }
            }
            54 => self.toggle_typewriter_mode(window, cx),
            55 => self.open_version_history(window, cx),
            56 => self.check_for_updates(true, cx),
            57 => self.open_update_dialog(window, cx),
            58 => self.toggle_distraction_free(ViewMode::Edit, window, cx),
            59 => self.open_template_picker(window, cx),
            60 => self.save_active_as_template(window, cx),
            61 => {
                if let Some(path) = self
                    .active_document()
                    .and_then(|doc| doc.read(cx).path.clone())
                {
                    self.toggle_pin(path, window, cx);
                } else {
                    self.set_status("Save the file before pinning it", cx);
                }
            }
            62 => self.new_file(DocumentKind::PlainText, window, cx),
            63 => self.new_file(DocumentKind::Json, window, cx),
            64 => self.new_drawing(window, cx),
            65 => self.open_task_inbox(window, cx),
            66 => self.open_backlinks(window, cx),
            _ => {}
        }
    }

    fn open_snippet_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_document().is_none() {
            self.set_status("Open a document before inserting a snippet", cx);
            return;
        }
        let command = self.snippet_picker.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_owner = owner.clone();
                    content.child(
                        Command::new(&command)
                            .w(px(560.))
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Insert Markdown snippet...")
                            .items(snippet_entries().iter().map(|(label, content)| {
                                CommandItem::new()
                                    .label(*label)
                                    .keywords([*content])
                                    .icon(IconName::Plus)
                                    .action(Box::new(SnippetPick))
                            }))
                            .on_confirm(move |index, window, cx| {
                                _ = confirm_owner.update(cx, |this, cx| {
                                    this.insert_snippet(index.row, window, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    )
                })
        });
    }

    fn insert_snippet(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some((label, content)) = snippet_entries().get(row).copied() else {
            return;
        };
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before inserting a snippet", cx);
            return;
        };
        document.update(cx, |document, cx| document.insert_text(content, window, cx));
        self.set_status(format!("Inserted {label}"), cx);
    }

    fn open_template_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let templates = crate::templates::list_templates();
        let command = self.templates_picker.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
            command.set_selected_index(Some(Default::default()), window, cx);
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            let templates = templates.clone();
            dialog
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_owner = owner.clone();
                    let confirm_templates = templates.clone();
                    content.child(
                        Command::new(&command)
                            .w(px(560.))
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("New document from template...")
                            .items(templates.iter().map(|template| {
                                CommandItem::new()
                                    .label(template.name.clone())
                                    .keywords([template
                                        .path
                                        .as_ref()
                                        .map(|path| path.display().to_string())
                                        .unwrap_or_else(|| "starter template".into())])
                                    .icon(IconName::FileText)
                                    .action(Box::new(TemplatePick))
                            }))
                            .on_confirm(move |index, window, cx| {
                                let Some(template) = confirm_templates.get(index.row).cloned()
                                else {
                                    return;
                                };
                                let owner = confirm_owner.clone();
                                window.close_dialog(cx);
                                window.defer(cx, move |window, cx| {
                                    _ = owner.update(cx, |this, cx| {
                                        this.new_from_template(template, window, cx)
                                    });
                                });
                            }),
                    )
                })
        });
    }

    fn new_from_template(
        &mut self,
        template: crate::templates::Template,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let content = crate::templates::fill_placeholders(
            &template.source,
            &template.name,
            chrono::Local::now(),
        );
        let document = cx.new(|cx| {
            let mut document =
                DocumentView::untitled_with(DocumentKind::Markdown, content, window, cx);
            document.set_mode(ViewMode::Edit, cx);
            document
        });
        self.add_document(document, window, cx);
        self.sync_explorer_selection(cx);
        self.focus_active(window, cx);
        self.set_status(
            format!("New document from template \"{}\"", template.name),
            cx,
        );
    }

    fn save_active_as_template(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before saving a template", cx);
            return;
        };
        let (kind, path, value) = document.read_with(cx, |document, cx| {
            (document.kind, document.path.clone(), document.value(cx))
        });
        if !kind.is_text_editable() {
            self.set_status("Templates can only be saved from text documents", cx);
            return;
        }
        if value.trim().is_empty() {
            self.set_status("The document is empty", cx);
            return;
        }
        let default_name = path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Template".to_string());
        let name_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(default_name)
                .placeholder("Template name")
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let name_input = name_input.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            let value = value.clone();
            dialog
                .title("Save as template")
                .w(px(440.))
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let name_input = name_input.clone();
                        window.defer(cx, move |window, cx| {
                            name_input.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let save_owner = owner.clone();
                    let save_input = name_input.clone();
                    let save_value = value.clone();
                    content.child(
                        v_flex()
                            .w_full()
                            .gap_3()
                            .p_4()
                            .child(Input::new(&name_input).w_full())
                            .child(
                                h_flex()
                                    .w_full()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("template-cancel")
                                            .outline()
                                            .label("Cancel")
                                            .on_click(|_, window, cx| {
                                                window.close_dialog(cx);
                                            }),
                                    )
                                    .child(
                                        Button::new("template-save")
                                            .primary()
                                            .label("Save template")
                                            .on_click(move |_, window, cx| {
                                                let name = save_input.read(cx).value().to_string();
                                                window.close_dialog(cx);
                                                _ = save_owner.update(cx, |this, cx| {
                                                    this.save_template_named(
                                                        name,
                                                        save_value.clone(),
                                                        cx,
                                                    );
                                                    this.focus_active(window, cx);
                                                });
                                            }),
                                    ),
                            ),
                    )
                })
        });
    }

    fn save_template_named(&mut self, name: String, content: String, cx: &mut Context<Self>) {
        match crate::templates::save_template(&name, &content) {
            Ok(path) => self.set_status(format!("Saved template {}", path.display()), cx),
            Err(error) => self.set_status(format!("Could not save template: {error}"), cx),
        }
    }

    fn open_version_history(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before using version history", cx);
            return;
        };
        let (kind, path) =
            document.read_with(cx, |document, _| (document.kind, document.path.clone()));
        if kind != DocumentKind::Markdown {
            self.set_status("Version history is available for Markdown documents", cx);
            return;
        }
        let Some(path) = path else {
            self.set_status("Save the document before using version history", cx);
            return;
        };
        let versions = crate::history::list_versions(&path);
        if versions.is_empty() {
            self.set_status("No saved versions yet", cx);
            return;
        }

        let command = self.version_picker.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
            command.set_selected_index(Some(Default::default()), window, cx);
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            let versions = versions.clone();
            dialog
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_owner = owner.clone();
                    let confirm_versions = versions.clone();
                    content.child(
                        Command::new(&command)
                            .w(px(560.))
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Preview a saved version…")
                            .items(versions.iter().map(|version| {
                                CommandItem::new()
                                    .label(crate::history::version_label(version))
                                    .keywords([version.name.clone()])
                                    .icon(IconName::Undo)
                                    .action(Box::new(VersionPick))
                            }))
                            .on_confirm(move |index, window, cx| {
                                let Some(version) = confirm_versions.get(index.row).cloned() else {
                                    return;
                                };
                                let confirm_owner = confirm_owner.clone();
                                window.close_dialog(cx);
                                window.defer(cx, move |window, cx| {
                                    _ = confirm_owner.update(cx, |this, cx| {
                                        this.preview_version(version, window, cx);
                                    });
                                });
                            }),
                    )
                })
        });
    }

    fn version_document(
        &mut self,
        version: &crate::history::DocumentVersion,
        cx: &mut Context<Self>,
    ) -> Option<Entity<DocumentView>> {
        let document = self.active_document().filter(|document| {
            let document = document.read(cx);
            document.kind == DocumentKind::Markdown
                && document
                    .path
                    .as_ref()
                    .is_some_and(|path| file_identity(path) == file_identity(&version.source_path))
        });
        if document.is_none() {
            self.set_status("Open the document that version belongs to", cx);
        }
        document
    }

    fn preview_version(
        &mut self,
        version: crate::history::DocumentVersion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.version_document(&version, cx) else {
            return;
        };
        let snapshot: SharedString = match crate::history::read_version(&version) {
            Ok(contents) => contents.into(),
            Err(error) => {
                self.set_status(format!("Could not read version: {error}"), cx);
                return;
            }
        };
        let current = document.read(cx);
        let current_contents = current.value(cx);
        let current_label = if current.is_dirty() {
            format!("{} bytes · Unsaved edits", current_contents.len())
        } else {
            format!("{} bytes", current_contents.len())
        };
        let snapshot_label = crate::history::version_label(&version);
        let current_text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Empty buffer")
                .default_value(current_contents)
        });
        let snapshot_text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Empty snapshot")
                .default_value(snapshot.clone())
        });
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let owner = owner.clone();
            let version = version.clone();
            let snapshot = snapshot.clone();
            let current_text = current_text.clone();
            let snapshot_text = snapshot_text.clone();
            let current_label = current_label.clone();
            let snapshot_label = snapshot_label.clone();
            dialog
                .title("Compare saved version")
                .centered()
                .w(px(880.))
                .content(move |content, window, cx| {
                    let viewport = window.viewport_size();
                    let stacked = viewport.width < px(620.);
                    let available = viewport.height - px(186.);
                    let height = if stacked { available / 2. } else { available };
                    let height = height.clamp(px(48.), px(400.));
                    let pane = |title: &'static str, label: &str, state: &Entity<TextareaState>| {
                        v_flex()
                            .min_w_0()
                            .when(stacked, |pane| pane.w_full())
                            .when(!stacked, |pane| pane.flex_1())
                            .gap_1()
                            .child(div().text_sm().font_semibold().child(title))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(label.to_owned()),
                            )
                            .child(
                                Textarea::new(state)
                                    .h(height)
                                    .readonly(true)
                                    .aria_label(title),
                            )
                    };
                    content.child(
                        h_flex()
                            .items_start()
                            .when(stacked, |layout| layout.flex_col())
                            .gap_3()
                            .child(pane("Current buffer", &current_label, &current_text))
                            .child(pane("Saved snapshot", &snapshot_label, &snapshot_text)),
                    )
                })
                .footer(
                    DialogFooter::new()
                        .flex_wrap()
                        .child(
                            Button::new("version-preview-cancel")
                                .outline()
                                .label("Cancel")
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            Button::new("version-preview-restore")
                                .primary()
                                .label("Restore")
                                .on_click(move |_, window, cx| {
                                    window.close_dialog(cx);
                                    _ = owner.update(cx, |this, cx| {
                                        this.restore_version(
                                            &version,
                                            snapshot.to_string(),
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                        ),
                )
        });
    }

    fn restore_version(
        &mut self,
        version: &crate::history::DocumentVersion,
        contents: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.version_document(version, cx) else {
            return;
        };
        let current = document.read(cx).value(cx);
        let restore_point_failed =
            crate::history::record_restore_point(&version.source_path, &current).is_err();
        document.update(cx, |document, cx| {
            let length = document.value(cx).len();
            document.set_mode(ViewMode::Edit, cx);
            document.replace_range(0..length, contents, window, cx);
        });
        self.focus_active(window, cx);
        let mut message = format!(
            "Restored version from {}; save to write it to disk",
            crate::history::version_label(version)
        );
        if restore_point_failed {
            message.push_str("; current contents were not backed up");
        }
        self.set_status(message, cx);
    }

    fn apply_line_operation(
        &mut self,
        operation: EditorLineOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before editing lines", cx);
            return;
        };
        let (kind, value, range) = document.read_with(cx, |document, cx| {
            (
                document.kind,
                document.value(cx),
                document.selected_range(cx),
            )
        });
        if !kind.is_text_editable() {
            self.set_status("Line operations require an editable text document", cx);
            return;
        }
        let result = match operation {
            EditorLineOperation::Duplicate => {
                crate::editor_ops::duplicate_lines(&value, range.start, range.end)
            }
            EditorLineOperation::MoveUp => {
                crate::editor_ops::move_lines(&value, range.start, range.end, true)
            }
            EditorLineOperation::MoveDown => {
                crate::editor_ops::move_lines(&value, range.start, range.end, false)
            }
            EditorLineOperation::Join => crate::editor_ops::join_line(&value, range.start),
        };
        if result.text == value {
            self.set_status("Line operation is not available here", cx);
            return;
        }
        document.update(cx, |document, cx| {
            document.apply_edit_result(result, window, cx);
        });
    }

    fn apply_markdown_format(
        &mut self,
        operation: crate::editor_format::FormatOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.active_document() else {
            return;
        };
        if document.read(cx).kind != crate::document::DocumentKind::Markdown {
            self.set_status("Markdown formatting requires a Markdown document", cx);
            return;
        }
        if document.read(cx).is_preview_only() {
            self.set_status("Switch to edit or split mode to format Markdown", cx);
            return;
        }
        document.update(cx, |document, cx| {
            document.apply_formatting(operation, window, cx);
        });
    }

    fn toggle_sidebar_or_bold(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor_focused = self.active_document().is_some_and(|document| {
            document.read(cx).kind == crate::document::DocumentKind::Markdown
                && document.read(cx).editor_is_focused(window, cx)
        });
        if editor_focused {
            self.apply_markdown_format(crate::editor_format::FormatOperation::Bold, window, cx);
        } else {
            self.toggle_sidebar(cx);
        }
    }

    fn apply_text_transform(
        &mut self,
        operation: crate::text_transform::TransformOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before transforming text", cx);
            return;
        };
        let (kind, value, range) = document.read_with(cx, |document, cx| {
            (
                document.kind,
                document.value(cx),
                document.selected_range(cx),
            )
        });
        if !kind.is_text_editable() {
            self.set_status("Text transforms require an editable text document", cx);
            return;
        }
        let result =
            crate::text_transform::apply_transform(&value, range.start, range.end, operation);
        if result.text == value {
            self.set_status("Text transform made no changes", cx);
            return;
        }
        document.update(cx, |document, cx| {
            document.apply_edit_result(result, window, cx);
            document.focus_editor(window, cx);
        });
    }

    fn open_go_to_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before jumping to a line", cx);
            return;
        };
        if !document.read(cx).kind.is_text_editable() {
            self.set_status("Go to line requires an editable text document", cx);
            return;
        }
        let line_input = cx.new(|cx| InputState::new(window, cx).placeholder("Line number"));
        cx.subscribe(&line_input, |this, input, event: &InputEvent, cx| {
            if matches!(
                event,
                InputEvent::PressEnter {
                    secondary: false,
                    ..
                }
            ) {
                let line = input.read(cx).value().trim().parse::<usize>().ok();
                this.go_to_line_without_window(line, cx);
            }
        })
        .detach();
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let line_input = line_input.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .title("Go to line")
                .w(px(360.))
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let line_input = line_input.clone();
                        window.defer(cx, move |window, cx| {
                            line_input.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let go_owner = owner.clone();
                    let go_input = line_input.clone();
                    content.child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .p_4()
                            .child(Input::new(&line_input).w_full())
                            .child(
                                Button::new("go-to-line-confirm")
                                    .primary()
                                    .label("Go")
                                    .on_click(move |_, window, cx| {
                                        let line =
                                            go_input.read(cx).value().trim().parse::<usize>().ok();
                                        _ = go_owner.update(cx, |this, cx| {
                                            this.go_to_line(line, window, cx);
                                        });
                                        window.close_dialog(cx);
                                    }),
                            ),
                    )
                })
        });
    }

    fn go_to_line_without_window(&mut self, line: Option<usize>, cx: &mut Context<Self>) {
        let Some(line) = line.filter(|line| *line > 0) else {
            self.set_status("Enter a valid line number", cx);
            return;
        };
        let Some(document) = self.active_document() else {
            return;
        };
        let offset = document.read_with(cx, |document, cx| {
            crate::editor_ops::line_start_offset(&document.value(cx), line)
        });
        let Some(offset) = offset else {
            self.set_status("Line number is outside the document", cx);
            return;
        };
        document.update(cx, |document, cx| document.select_offset(offset, cx));
        self.set_status(format!("Line {line}"), cx);
    }

    fn go_to_line(&mut self, line: Option<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line) = line.filter(|line| *line > 0) else {
            self.set_status("Enter a valid line number", cx);
            return;
        };
        let Some(document) = self.active_document() else {
            return;
        };
        let offset = document.read_with(cx, |document, cx| {
            crate::editor_ops::line_start_offset(&document.value(cx), line)
        });
        let Some(offset) = offset else {
            self.set_status("Line number is outside the document", cx);
            return;
        };
        document.update(cx, |document, cx| {
            document.reveal_offset(offset, window, cx);
            document.focus_editor(window, cx);
        });
        self.set_status(format!("Line {line}"), cx);
    }

    fn open_table_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a Markdown document before editing a table", cx);
            return;
        };
        let Some(table) = document.read_with(cx, |document, cx| document.table_at_cursor(cx))
        else {
            self.set_status("Place the cursor inside a Markdown table", cx);
            return;
        };
        if table.rows.len() > 50 || table.alignments.len() > 12 {
            self.set_status("Table is too large for the visual editor", cx);
            return;
        }
        let inputs = table
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| {
                        cx.new(|cx| InputState::new(window, cx).default_value(cell.clone()))
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let owner = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let inputs = inputs.clone();
            let table = table.clone();
            let owner = owner.clone();
            dialog
                .title("Edit table")
                .w(px(900.))
                .content(move |content, _, cx| {
                    let column_controls = h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().w(px(64.)))
                        .children((0..table.alignments.len()).map(|column| {
                            h_flex()
                                .w(px(132.))
                                .justify_center()
                                .gap_1()
                                .child(table_operation_button(
                                    ("table-column-left", column),
                                    "<",
                                    owner.clone(),
                                    table.clone(),
                                    inputs.clone(),
                                    TableOperation::MoveColumn(column, true),
                                ))
                                .child(table_operation_button(
                                    ("table-column-align", column),
                                    "A",
                                    owner.clone(),
                                    table.clone(),
                                    inputs.clone(),
                                    TableOperation::CycleAlignment(column),
                                ))
                                .child(table_operation_button(
                                    ("table-column-remove", column),
                                    "x",
                                    owner.clone(),
                                    table.clone(),
                                    inputs.clone(),
                                    TableOperation::RemoveColumn(column),
                                ))
                                .child(table_operation_button(
                                    ("table-column-right", column),
                                    ">",
                                    owner.clone(),
                                    table.clone(),
                                    inputs.clone(),
                                    TableOperation::MoveColumn(column, false),
                                ))
                                .into_any_element()
                        }))
                        .into_any_element();
                    let rows = inputs
                        .iter()
                        .enumerate()
                        .map(|(row_index, row)| {
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    v_flex()
                                        .w(px(64.))
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(if row_index == 0 {
                                                    "Header".to_string()
                                                } else {
                                                    format!("Row {row_index}")
                                                }),
                                        )
                                        .when(row_index > 0, |controls| {
                                            controls.child(
                                                h_flex()
                                                    .gap_1()
                                                    .child(table_operation_button(
                                                        ("table-row-up", row_index),
                                                        "^",
                                                        owner.clone(),
                                                        table.clone(),
                                                        inputs.clone(),
                                                        TableOperation::MoveRow(row_index, true),
                                                    ))
                                                    .child(table_operation_button(
                                                        ("table-row-down", row_index),
                                                        "v",
                                                        owner.clone(),
                                                        table.clone(),
                                                        inputs.clone(),
                                                        TableOperation::MoveRow(row_index, false),
                                                    ))
                                                    .child(table_operation_button(
                                                        ("table-row-remove", row_index),
                                                        "x",
                                                        owner.clone(),
                                                        table.clone(),
                                                        inputs.clone(),
                                                        TableOperation::RemoveRow(row_index),
                                                    )),
                                            )
                                        }),
                                )
                                .children(
                                    row.iter().map(|input| {
                                        Input::new(input).w(px(132.)).into_any_element()
                                    }),
                                )
                                .into_any_element()
                        })
                        .collect::<Vec<_>>();
                    let apply_owner = owner.clone();
                    let apply_inputs = inputs.clone();
                    let apply_table = table.clone();
                    let add_row_owner = owner.clone();
                    let add_row_inputs = inputs.clone();
                    let add_row_table = table.clone();
                    let add_column_owner = owner.clone();
                    let add_column_inputs = inputs.clone();
                    let add_column_table = table.clone();
                    content.child(
                        v_flex()
                            .gap_3()
                            .p_4()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .max_h(px(430.))
                                    .overflow_y_scrollbar()
                                    .child(column_controls)
                                    .children(rows),
                            )
                            .child(
                                h_flex()
                                    .justify_end()
                                    .gap_2()
                                    .child(
                                        Button::new("table-add-row")
                                            .outline()
                                            .label("Add row")
                                            .on_click(move |_, window, cx| {
                                                perform_table_operation(
                                                    add_row_owner.clone(),
                                                    add_row_table.clone(),
                                                    add_row_inputs.clone(),
                                                    TableOperation::AddRow,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("table-add-column")
                                            .outline()
                                            .label("Add column")
                                            .on_click(move |_, window, cx| {
                                                perform_table_operation(
                                                    add_column_owner.clone(),
                                                    add_column_table.clone(),
                                                    add_column_inputs.clone(),
                                                    TableOperation::AddColumn,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                                    .child(
                                        Button::new("table-apply")
                                            .primary()
                                            .label("Apply")
                                            .on_click(move |_, window, cx| {
                                                perform_table_operation(
                                                    apply_owner.clone(),
                                                    apply_table.clone(),
                                                    apply_inputs.clone(),
                                                    TableOperation::None,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    ),
                            ),
                    )
                })
        });
    }

    fn read_table_inputs(&self, inputs: &[Vec<Entity<InputState>>], cx: &App) -> Vec<Vec<String>> {
        inputs
            .iter()
            .map(|row| {
                row.iter()
                    .map(|input| input.read(cx).value().to_string())
                    .collect()
            })
            .collect()
    }

    fn apply_table_edit(
        &mut self,
        mut table: MarkdownTable,
        rows: Vec<Vec<String>>,
        operation: TableOperation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        table.set_cells(rows);
        match operation {
            TableOperation::None => {}
            TableOperation::AddRow => table.add_row(),
            TableOperation::AddColumn => table.add_column(),
            TableOperation::RemoveRow(index) => table.remove_row(index),
            TableOperation::MoveRow(index, upward) => table.move_row(index, upward),
            TableOperation::RemoveColumn(index) => table.remove_column(index),
            TableOperation::MoveColumn(index, left) => table.move_column(index, left),
            TableOperation::CycleAlignment(index) => table.cycle_alignment(index),
        }
        let replacement = emit_table(&table);
        let range = table.start..table.end;
        let Some(document) = self.active_document() else {
            return;
        };
        document.update(cx, |document, cx| {
            document.replace_range(range, replacement, window, cx);
        });
        self.set_status(operation.status_message(), cx);
    }

    fn open_workspace_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.space.root_dir.is_none() {
            self.set_status("Open a folder before replacing in the workspace", cx);
            return;
        }

        let query_input = cx.new(|cx| InputState::new(window, cx).placeholder("Find"));
        let replacement_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Replace with"));
        let case_sensitive = Rc::new(Cell::new(false));
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));

        window.open_dialog(cx, move |dialog, _, _| {
            let query_input = query_input.clone();
            let replacement_input = replacement_input.clone();
            let case_sensitive = case_sensitive.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .title("Replace in workspace")
                .w(px(560.))
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let query_input = query_input.clone();
                        window.defer(cx, move |window, cx| {
                            query_input.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let replace_owner = owner.clone();
                    let replace_query = query_input.clone();
                    let replace_replacement = replacement_input.clone();
                    let replace_case_sensitive = case_sensitive.clone();
                    content.child(
                        v_flex()
                            .w_full()
                            .gap_3()
                            .p_4()
                            .child(Input::new(&query_input).w_full())
                            .child(Input::new(&replacement_input).w_full())
                            .child(
                                Checkbox::new("workspace-case-sensitive")
                                    .label("Case sensitive")
                                    .checked(case_sensitive.get())
                                    .on_click({
                                        let case_sensitive = case_sensitive.clone();
                                        move |checked, _, _| {
                                            case_sensitive.set(*checked);
                                        }
                                    }),
                            )
                            .child(
                                h_flex().w_full().justify_end().gap_2().child(
                                    Button::new("workspace-replace-all")
                                        .primary()
                                        .label("Replace all")
                                        .on_click(move |_, window, cx| {
                                            let query = replace_query.read(cx).value().to_string();
                                            let replacement =
                                                replace_replacement.read(cx).value().to_string();
                                            let sensitive = replace_case_sensitive.get();
                                            _ = replace_owner.update(cx, |this, cx| {
                                                this.replace_in_workspace(
                                                    query,
                                                    replacement,
                                                    sensitive,
                                                    window,
                                                    cx,
                                                );
                                            });
                                            window.close_dialog(cx);
                                        }),
                                ),
                            ),
                    )
                })
        });
    }

    fn replace_in_workspace(
        &mut self,
        query: String,
        replacement: String,
        case_sensitive: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.space.root_dir.clone() else {
            self.set_status("Open a folder before replacing in the workspace", cx);
            return;
        };
        if query.is_empty() {
            self.set_status("Enter text to find before replacing", cx);
            return;
        }

        let dirty_paths = self
            .open_documents()
            .filter_map(|document| {
                document.read_with(cx, |document, _| {
                    document
                        .is_dirty()
                        .then(|| {
                            document
                                .path
                                .clone()
                                .map(|path| path.canonicalize().unwrap_or(path))
                        })
                        .flatten()
                })
            })
            .collect::<std::collections::HashSet<_>>();
        let canonical_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        let mut files_changed = 0usize;
        let mut replacements = 0usize;
        let mut skipped_dirty = 0usize;
        let mut errors = 0usize;

        for path in collect_files(&root, 1_000) {
            if !DocumentKind::from_path(&path).is_text_editable() {
                continue;
            }
            if std::fs::symlink_metadata(&path)
                .is_ok_and(|metadata| metadata.file_type().is_symlink())
            {
                continue;
            }
            let Ok(metadata) = std::fs::metadata(&path) else {
                continue;
            };
            let canonical_path = path.canonicalize().unwrap_or_else(|_| path.clone());
            if metadata.len() > 512_000
                || metadata.permissions().readonly()
                || dirty_paths.contains(&canonical_path)
            {
                skipped_dirty += usize::from(dirty_paths.contains(&canonical_path));
                continue;
            }
            if !canonical_path.starts_with(&canonical_root) {
                continue;
            }
            let Ok((content, format)) = crate::text_file::read_text(&path) else {
                continue;
            };
            let result = crate::workspace::apply_replacements(
                &content,
                &query,
                &replacement,
                case_sensitive,
            );
            if result.count == 0 {
                continue;
            }
            match write_file_atomically(&path, format.encode(&result.result)) {
                Ok(()) => {
                    files_changed += 1;
                    replacements += result.count;
                }
                Err(_) => errors += 1,
            }
        }

        for document in self.space.documents.clone() {
            let should_reload = document.read_with(cx, |document, _| {
                !document.is_dirty() && document.externally_changed()
            });
            if should_reload {
                _ = document.update(cx, |document, cx| {
                    document.reload_from_disk(false, window, cx)
                });
            }
        }

        let mut message = format!(
            "Replaced {replacements} occurrence{} in {files_changed} file{}",
            if replacements == 1 { "" } else { "s" },
            if files_changed == 1 { "" } else { "s" },
        );
        if skipped_dirty > 0 {
            message.push_str(&format!("; skipped {skipped_dirty} dirty file"));
        }
        if errors > 0 {
            message.push_str(&format!("; {errors} write error"));
        }
        self.set_status(message, cx);
    }

    fn check_links(&mut self, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a document before checking links", cx);
            return;
        };
        let (content, document_dir) = document.read_with(cx, |document, cx| {
            (
                document.value(cx),
                document
                    .path
                    .as_ref()
                    .and_then(|path| path.parent())
                    .map(std::path::Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from(".")),
            )
        });
        let broken =
            crate::links::broken_links(&content, &document_dir, self.space.root_dir.as_deref());
        if broken.is_empty() {
            self.set_status("All document links resolve", cx);
        } else {
            let first = &broken[0];
            self.set_status(
                format!(
                    "{} broken link{}; first: '{}' on line {}",
                    broken.len(),
                    if broken.len() == 1 { "" } else { "s" },
                    first.target,
                    first.line
                ),
                cx,
            );
        }
    }

    fn open_daily_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.space.root_dir.clone() else {
            self.set_status("Open a folder before using daily notes", cx);
            return;
        };
        let directory = root.join("daily");
        if let Err(error) = std::fs::create_dir_all(&directory) {
            self.set_status(format!("Could not create daily notes folder: {error}"), cx);
            return;
        }
        let date = chrono::Local::now().format("%Y-%m-%d");
        let path = directory.join(format!("{date}.md"));
        if !path.exists()
            && let Err(error) = std::fs::write(
                &path,
                format!("# {date}\n\n## Notes\n\n## Tasks\n\n- [ ] \n"),
            )
        {
            self.set_status(format!("Could not create daily note: {error}"), cx);
            return;
        }
        self.open_path(path, window, cx);
        self.set_status("Opened today's daily note", cx);
    }

    fn open_workspace_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.space.root_dir.is_none() && self.active_document().is_none() {
            self.set_status("Open a file or folder before searching", cx);
            return;
        }
        self.search_results.clear();
        let command = self.workspace_search.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let query_owner = owner.clone();
                    let confirm_owner = owner.clone();
                    let results = owner
                        .read_with(cx, |this, _| this.search_results.clone())
                        .unwrap_or_default();
                    content.child(
                        Command::new(&command)
                            .w(px(680.))
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Search workspace content...")
                            .filterable(false)
                            .items(results.iter().map(|result| {
                                let name = result
                                    .path
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("file");
                                CommandItem::new()
                                    .label(format!("{}:{} — {}", name, result.line, result.text))
                                    .keywords([result.path.display().to_string()])
                                    .icon(IconName::Search)
                                    .action(Box::new(WorkspaceSearchPick))
                            }))
                            .on_query(move |query, _, cx| {
                                _ = query_owner.update(cx, |this, cx| {
                                    let root = this.space.root_dir.clone().or_else(|| {
                                        this.active_document()
                                            .and_then(|document| document.read(cx).path.clone())
                                            .and_then(|path| {
                                                path.parent().map(|parent| parent.to_path_buf())
                                            })
                                    });
                                    this.search_results = root
                                        .as_deref()
                                        .map(|root| search_files(root, query, 100))
                                        .unwrap_or_default();
                                    cx.notify();
                                });
                            })
                            .on_confirm(move |index, window, cx| {
                                _ = confirm_owner.update(cx, |this, cx| {
                                    if let Some(result) =
                                        this.search_results.get(index.row).cloned()
                                    {
                                        this.open_path(result.path, window, cx);
                                        if let Some(document) = this.active_document() {
                                            document.update(cx, |document, cx| {
                                                document.reveal_offset(result.offset, window, cx);
                                            });
                                        }
                                    }
                                });
                                window.close_dialog(cx);
                            }),
                    )
                })
        });
    }

    fn open_markdown_buffers(&self, cx: &App) -> HashMap<PathBuf, String> {
        self.space
            .documents
            .iter()
            .filter_map(|document| {
                let document = document.read(cx);
                let path = document.path.as_ref()?;
                (document.kind == DocumentKind::Markdown)
                    .then(|| (file_identity(path), document.value(cx)))
            })
            .collect()
    }

    fn open_task_inbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.space.root_dir.clone() else {
            self.set_status("Open a folder to use the Task Inbox", cx);
            return;
        };
        let active_space = self.active_space;
        let open_buffers = self.open_markdown_buffers(cx);
        let scan = cx.background_executor().spawn({
            let root = root.clone();
            async move { collect_workspace_tasks(&root, &open_buffers, 300) }
        });
        cx.spawn_in(window, async move |this, window| {
            let tasks = scan.await;
            _ = this.update_in(window, |this, window, cx| {
                if this.active_space == active_space && this.space.root_dir.as_ref() == Some(&root)
                {
                    this.show_task_inbox(root, tasks, window, cx);
                }
            });
        })
        .detach();
    }

    fn show_task_inbox(
        &self,
        root: PathBuf,
        tasks: Vec<WorkspaceTask>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command = cx.new(|cx| CommandState::new(window, cx));
        let owner = cx.weak_entity();
        let tasks = Rc::new(tasks);
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let tasks = tasks.clone();
            let root = root.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .title("Task Inbox")
                .w(px(620.))
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_tasks = tasks.clone();
                    let root = root.clone();
                    let owner = owner.clone();
                    let empty_message = if tasks.is_empty() {
                        "No unchecked Markdown tasks found in this workspace"
                    } else {
                        "No matching tasks"
                    };
                    content.child(
                        Command::new(&command)
                            .w_full()
                            .max_h(
                                (window.viewport_size().height - px(150.)).clamp(px(90.), px(350.)),
                            )
                            .bordered(false)
                            .placeholder("Filter by task or file…")
                            .highlight_matches(true)
                            .items(tasks.iter().map(|entry| {
                                CommandItem::new()
                                    .label(format!(
                                        "{}:{} — {}",
                                        entry.relative_path.display(),
                                        entry.task.line,
                                        entry.task.text
                                    ))
                                    .action(Box::new(WorkspaceTaskPick))
                            }))
                            .empty(move |_, _, _| div().p_3().text_sm().child(empty_message))
                            .on_confirm(move |index, window, cx| {
                                let Some(entry) = confirm_tasks.get(index.row) else {
                                    return;
                                };
                                let path = root.join(&entry.relative_path);
                                let offset = entry.task.source.start;
                                let owner = owner.clone();
                                window.close_dialog(cx);
                                window.defer(cx, move |window, cx| {
                                    _ = owner.update(cx, |this, cx| {
                                        let identity = file_identity(&path);
                                        this.open_path(path, window, cx);
                                        if let Some(index) = this.document_index(&identity, cx) {
                                            this.space.documents[index].update(
                                                cx,
                                                |document, cx| {
                                                    document.reveal_offset(offset, window, cx);
                                                },
                                            );
                                            this.focus_active(window, cx);
                                        }
                                    });
                                });
                            }),
                    )
                })
        });
    }

    fn open_backlinks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.active_document() else {
            self.set_status("Open a saved Markdown document to find backlinks", cx);
            return;
        };
        let data = document.read(cx);
        let Some(path) = data
            .path
            .clone()
            .filter(|_| data.kind == DocumentKind::Markdown)
        else {
            self.set_status("Open a saved Markdown document to find backlinks", cx);
            return;
        };
        let Some(root) = self.space.root_dir.clone() else {
            self.set_status("Open a folder to find backlinks", cx);
            return;
        };
        let active_space = self.active_space;
        let open_buffers = self.open_markdown_buffers(cx);
        let scan = cx.background_executor().spawn({
            let root = root.clone();
            let path = path.clone();
            async move { find_backlinks(&root, &path, &open_buffers, 300) }
        });
        let document = document.downgrade();
        cx.spawn_in(window, async move |this, window| {
            let matches = scan.await;
            _ = this.update_in(window, |this, window, cx| {
                if this.active_space == active_space
                    && this.space.root_dir.as_ref() == Some(&root)
                    && this.active_document().is_some_and(|active| {
                        document.upgrade().as_ref() == Some(&active)
                            && active.read(cx).path.as_ref() == Some(&path)
                    })
                {
                    this.show_backlinks(root, matches, window, cx);
                }
            });
        })
        .detach();
    }

    fn show_backlinks(
        &self,
        root: PathBuf,
        matches: Vec<SearchMatch>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command = cx.new(|cx| CommandState::new(window, cx));
        let owner = cx.weak_entity();
        let matches = Rc::new(matches);
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let matches = matches.clone();
            let root = root.clone();
            let focus_on_mount = focus_on_mount.clone();
            dialog
                .title("Find Backlinks")
                .w(px(620.))
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_matches = matches.clone();
                    let owner = owner.clone();
                    let empty_message = if matches.is_empty() {
                        "No backlinks found in this workspace"
                    } else {
                        "No matching backlinks"
                    };
                    content.child(
                        Command::new(&command)
                            .w_full()
                            .max_h(
                                (window.viewport_size().height - px(150.)).clamp(px(90.), px(350.)),
                            )
                            .bordered(false)
                            .placeholder("Filter by file or link…")
                            .highlight_matches(true)
                            .items(matches.iter().map(|entry| {
                                let relative =
                                    entry.path.strip_prefix(&root).unwrap_or(&entry.path);
                                CommandItem::new()
                                    .label(format!(
                                        "{}:{} — {}",
                                        relative.display(),
                                        entry.line,
                                        entry.text
                                    ))
                                    .action(Box::new(BacklinkPick))
                            }))
                            .empty(move |_, _, _| div().p_3().text_sm().child(empty_message))
                            .on_confirm(move |index, window, cx| {
                                let Some(entry) = confirm_matches.get(index.row) else {
                                    return;
                                };
                                let path = entry.path.clone();
                                let offset = entry.offset;
                                let owner = owner.clone();
                                window.close_dialog(cx);
                                window.defer(cx, move |window, cx| {
                                    _ = owner.update(cx, |this, cx| {
                                        let identity = file_identity(&path);
                                        this.open_path(path, window, cx);
                                        if let Some(index) = this.document_index(&identity, cx) {
                                            this.space.documents[index].update(
                                                cx,
                                                |document, cx| {
                                                    document.reveal_offset(offset, window, cx);
                                                },
                                            );
                                            this.focus_active(window, cx);
                                        }
                                    });
                                });
                            }),
                    )
                })
        });
    }

    fn toggle_distraction_free(
        &mut self,
        target: ViewMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.active_document() else {
            return;
        };
        let Some(session) =
            FocusSession::toggle(self.focus_session, target, document.read(cx).mode())
        else {
            self.exit_distraction_free(window, cx);
            return;
        };
        self.focus_session = Some(session);
        document.update(cx, |doc, cx| doc.set_mode(target, cx));
        self.clear_status(cx);
        self.focus_active(window, cx);
    }

    fn restore_view(&mut self, cx: &mut Context<Self>) {
        if let Some(session) = self.focus_session.take()
            && let Some(document) = self.active_document()
        {
            document.update(cx, |doc, cx| doc.set_mode(session.previous, cx));
        }
    }

    fn exit_distraction_free(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.restore_view(cx);
        self.focus_active(window, cx);
        cx.notify();
    }

    fn open_quick_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let recent = recent_files(self.recent_paths.iter().cloned());
        let recent_ids: HashSet<_> = recent.iter().map(|path| file_identity(path)).collect();
        let paths = self
            .space
            .root_dir
            .as_ref()
            .map(|root| collect_files(root, 500))
            .unwrap_or_default();
        let open = self
            .space
            .documents
            .iter()
            .filter_map(|document| document.read(cx).path.clone());
        let other: Vec<_> = unique_existing_files(paths.into_iter().chain(open))
            .filter(|path| !recent_ids.contains(&file_identity(path)))
            .collect();
        let other_label = if self.space.root_dir.is_some() {
            "Workspace and open files"
        } else {
            "Open files"
        };

        let command = self.quick_open.clone();
        command.update(cx, |command, cx| {
            command.set_query("", window, cx);
        });
        let owner = cx.weak_entity();
        let focus_on_mount = Rc::new(Cell::new(true));
        window.open_dialog(cx, move |dialog, _, _| {
            let command = command.clone();
            let owner = owner.clone();
            let focus_on_mount = focus_on_mount.clone();
            let recent = recent.clone();
            let other = other.clone();
            dialog
                .w(px(620.))
                .close_button(false)
                .p_0()
                .content(move |content, window, cx| {
                    if focus_on_mount.replace(false) {
                        let command = command.clone();
                        window.defer(cx, move |window, cx| {
                            command.read(cx).focus_handle(cx).focus(window, cx);
                        });
                    }
                    let confirm_owner = owner.clone();
                    let recent_paths = recent.clone();
                    let browse_owner = owner.clone();
                    let other_paths = other.clone();
                    content.child(
                        Command::new(&command)
                            .w_full()
                            .max_h(
                                (window.viewport_size().height - px(120.))
                                    .clamp(px(100.), px(350.)),
                            )
                            .bordered(false)
                            .rounded(cx.theme().radius_lg)
                            .placeholder("Find a file…")
                            .highlight_matches(true)
                            .group(
                                CommandGroup::new()
                                    .label("Recent files")
                                    .items(recent.iter().map(|path| quick_open_item(path))),
                            )
                            .group(
                                CommandGroup::new()
                                    .label(other_label)
                                    .items(other.iter().map(|path| quick_open_item(path))),
                            )
                            .empty(|_, _, _| div().p_3().text_sm().child("No matching files"))
                            .footer(move |_, _, cx| {
                                let owner = browse_owner.clone();
                                Button::new("browse-files")
                                    .ghost()
                                    .small()
                                    .icon(IconName::FolderOpen)
                                    .label("Browse files…")
                                    .on_click(move |_, window, cx| {
                                        window.close_dialog(cx);
                                        let owner = owner.clone();
                                        window.defer(cx, move |window, cx| {
                                            _ = owner.update(cx, |this, cx| {
                                                this.open_file_action(window, cx);
                                            });
                                        });
                                    })
                                    .text_color(cx.theme().muted_foreground)
                            })
                            .on_confirm(move |index, window, cx| {
                                let paths = if index.section == 0 {
                                    &recent_paths
                                } else {
                                    &other_paths
                                };
                                if let Some(path) = paths.get(index.row).cloned() {
                                    window.close_dialog(cx);
                                    let owner = confirm_owner.clone();
                                    window.defer(cx, move |window, cx| {
                                        _ = owner.update(cx, |this, cx| {
                                            this.open_path(path, window, cx);
                                        });
                                    });
                                }
                            }),
                    )
                })
        });
    }

    pub(crate) fn distraction_free(&self) -> bool {
        self.focus_session.is_some()
    }

    fn toggle_pin(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = pin_index(&self.pinned_paths, &path) {
            self.pinned_paths.remove(index);
        } else {
            self.pinned_paths.insert(0, path);
            self.space.sidebar_visible = true;
        }
        self.persist(cx);
        self.focus_active(window, cx);
        cx.notify();
    }

    fn format_menu(&self, cx: &Context<Self>) -> impl IntoElement {
        use crate::editor_format::FormatOperation::*;
        use gpui_kit::assets::IconName as Glyph;
        let formats = [
            ("Bold", Glyph::Bold, Bold),
            ("Italic", Glyph::Italic, Italic),
            ("Strikethrough", Glyph::Strikethrough, Strikethrough),
            ("Inline code", Glyph::Code, InlineCode),
            ("Insert link", Glyph::Link, Link),
            ("Task list", Glyph::SquareCheck, TaskList),
            ("Bulleted list", Glyph::List, BulletList),
            ("Numbered list", Glyph::ListOrdered, OrderedList),
            ("Blockquote", Glyph::Quote, Quote),
            ("Insert table", Glyph::Table, Table),
            ("Code block", Glyph::SquareCode, CodeBlock),
            ("Horizontal rule", Glyph::Minus, HorizontalRule),
        ];

        let owner = cx.weak_entity();
        Button::new("format")
            .ghost()
            .small()
            .label("Aa")
            .tooltip("Format Markdown")
            .accessibility_label("Format Markdown")
            .dropdown_menu(move |mut menu, _, _| {
                menu = menu.scrollable(true);
                for (label, icon, operation) in formats.iter().cloned() {
                    let owner = owner.clone();
                    menu = menu.item(PopupMenuItem::new(label).icon(icon).on_click(
                        move |_, window, cx| {
                            _ = owner.update(cx, |app, cx| {
                                app.apply_markdown_format(operation, window, cx)
                            });
                        },
                    ));
                }
                menu.separator()
                    .menu("Insert snippet", Box::new(SnippetPicker))
            })
    }

    fn view_menu(&self, current: ViewMode, cx: &Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let width = self.settings.page_width;
        Button::new("document-view")
            .ghost()
            .small()
            .label(current.label())
            .child(IconName::ChevronDown)
            .tooltip("View, page width and zoom")
            .accessibility_label("Document view")
            .dropdown_menu(move |mut menu, _, _| {
                menu = menu.scrollable(true);
                for mode in [ViewMode::Edit, ViewMode::Split, ViewMode::Preview] {
                    let owner = owner.clone();
                    menu = menu.item(
                        PopupMenuItem::new(mode.label())
                            .checked(current == mode)
                            .on_click(move |_, window, cx| {
                                _ = owner.update(cx, |app, cx| {
                                    if let Some(doc) = app.active_document() {
                                        doc.update(cx, |doc, cx| doc.set_mode(mode, cx));
                                        app.focus_active(window, cx);
                                        app.persist(cx);
                                    }
                                });
                            }),
                    );
                }
                menu = menu.separator().label("Page width");
                for option in PageWidth::ALL {
                    let owner = owner.clone();
                    menu = menu.item(
                        PopupMenuItem::new(option.label())
                            .checked(width == option)
                            .on_click(move |_, window, cx| {
                                _ = owner.update(cx, |app, cx| {
                                    app.toggle_setting(
                                        SettingsToggle::PageWidth(option),
                                        window,
                                        cx,
                                    );
                                    app.focus_active(window, cx);
                                });
                            }),
                    );
                }
                menu.separator()
                    .menu("Zoom in", Box::new(ZoomIn))
                    .menu("Zoom out", Box::new(ZoomOut))
                    .menu("Reset zoom", Box::new(ZoomReset))
                    .separator()
                    .menu("Focus mode", Box::new(ToggleFocus))
                    .menu("Reading mode", Box::new(ToggleReading))
            })
    }

    fn text_menu(
        &self,
        kind: DocumentKind,
        format: crate::text_file::TextFormat,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let owner = cx.weak_entity();
        let json = kind == DocumentKind::Json;
        let wrap = self.settings.editor_word_wrap;
        let numbers = self.settings.editor_line_numbers;
        Button::new("text-options")
            .ghost()
            .small()
            .label(if json { "JSON" } else { "Text" })
            .child(IconName::ChevronDown)
            .tooltip("Document tools and editor settings")
            .dropdown_menu(move |mut menu, _, _| {
                menu = menu.scrollable(true).label(format!(
                    "{} · {}",
                    format.label(),
                    format.line_ending()
                ));
                if json {
                    for (label, action) in [
                        ("Validate JSON", JsonAction::Validate),
                        ("Format JSON", JsonAction::Format),
                        ("Minify JSON", JsonAction::Minify),
                    ] {
                        let owner = owner.clone();
                        menu =
                            menu.item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
                                _ = owner.update(cx, |app, cx| {
                                    if let Some(doc) = app.active_document() {
                                        let result = doc.update(cx, |doc, cx| {
                                            doc.json_action(action, window, cx)
                                        });
                                        match result {
                                            Ok(message) => app.set_status(message, cx),
                                            Err(error) => {
                                                app.set_status(format!("JSON · {error}"), cx)
                                            }
                                        }
                                        app.focus_active(window, cx);
                                    }
                                });
                            }));
                    }
                    menu = menu.separator();
                }
                menu = menu
                    .menu("Go to line", Box::new(GoToLine))
                    .separator()
                    .label("Editor settings");
                for (label, setting, checked) in [
                    ("Word wrap", SettingsToggle::WordWrap, wrap),
                    ("Line numbers", SettingsToggle::LineNumbers, numbers),
                ] {
                    let owner = owner.clone();
                    menu = menu.item(PopupMenuItem::new(label).checked(checked).on_click(
                        move |_, window, cx| {
                            _ = owner.update(cx, |app, cx| {
                                app.toggle_setting(setting, window, cx);
                                app.focus_active(window, cx);
                            });
                        },
                    ));
                }
                menu.separator()
                    .menu("Zoom in", Box::new(ZoomIn))
                    .menu("Zoom out", Box::new(ZoomOut))
                    .menu("Reset zoom", Box::new(ZoomReset))
                    .menu("Focus mode", Box::new(ToggleFocus))
            })
    }

    fn new_tab_menu(menu: PopupMenu) -> PopupMenu {
        menu.menu("New note", Box::new(NewTab))
            .menu("New Excalidraw", Box::new(NewDrawing))
    }

    fn workspace_menu(&self, spaces_in_overflow: bool, cx: &Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let file = self
            .active_document()
            .and_then(|doc| doc.read(cx).path.clone());
        let dark = cx.theme().is_dark();
        Button::new("workspace-commands")
            .ghost()
            .small()
            .icon(IconName::Ellipsis)
            .accessibility_label("More actions")
            .tooltip("More actions")
            .dropdown_menu(move |mut menu, window, cx| {
                menu = Self::new_tab_menu(
                    menu.scrollable(true)
                        .menu("Command palette", Box::new(CommandPalette))
                        .separator(),
                )
                .menu("Open file", Box::new(OpenFile))
                .menu("Open folder", Box::new(OpenFolder))
                .menu("Quick open", Box::new(QuickOpen))
                .menu("Task Inbox", Box::new(WorkspaceTasks))
                .menu("Find Backlinks", Box::new(FindBacklinks));
                if spaces_in_overflow {
                    let spaces_owner = owner.clone();
                    menu = menu.submenu("Spaces", window, cx, move |menu, _, cx| {
                        Self::spaces_menu(menu, &spaces_owner, cx)
                    });
                }
                if let Some(path) = file.clone() {
                    let pinned = owner
                        .upgrade()
                        .is_some_and(|app| pin_index(&app.read(cx).pinned_paths, &path).is_some());
                    let pin = owner.clone();
                    let copy = owner.clone();
                    menu = menu
                        .separator()
                        .item(
                            PopupMenuItem::new(if pinned {
                                "Unpin file"
                            } else {
                                "Pin to sidebar"
                            })
                            .on_click(move |_, window, cx| {
                                _ = pin
                                    .update(cx, |app, cx| app.toggle_pin(path.clone(), window, cx));
                            }),
                        )
                        .item(
                            PopupMenuItem::new("Copy file path").on_click(move |_, _, cx| {
                                _ = copy.update(cx, |app, cx| app.copy_file_path(cx));
                            }),
                        );
                }
                menu.separator()
                    .menu("Terminal", Box::new(ToggleTerminal))
                    .menu(
                        if dark { "Light theme" } else { "Dark theme" },
                        Box::new(ToggleTheme),
                    )
                    .menu("Settings", Box::new(OpenSettings))
            })
    }

    fn render_header(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let show_spaces = width >= px(560.);
        let active = self.active_document();
        let markdown = active
            .as_ref()
            .map(|doc| doc.read(cx))
            .filter(|doc| doc.kind == DocumentKind::Markdown);
        let mode = markdown.map(|doc| doc.mode());
        let text_doc = active
            .as_ref()
            .map(|doc| doc.read(cx))
            .filter(|doc| matches!(doc.kind, DocumentKind::PlainText | DocumentKind::Json));
        let text_options = text_doc.map(|doc| (doc.kind, doc.text_format));
        let zoom = markdown
            .or(text_doc)
            .map(DocumentView::zoom)
            .filter(|zoom| *zoom != 1. && width >= px(600.));
        let stats = markdown
            .or(text_doc)
            .filter(|_| width >= px(840.))
            .map(|doc| doc.reading_details(cx));
        let update_version = self
            .ready_update
            .as_ref()
            .map(|update| update.version.clone());
        h_flex()
            .w_full()
            .h_10()
            .flex_none()
            .gap_1()
            .px_2()
            .when(active.is_some() || self.space.sidebar_visible, |bar| {
                bar.border_b_1().border_color(cx.theme().border)
            })
            .bg(cx.theme().background)
            .text_color(cx.theme().muted_foreground)
            .child(
                Button::new("workspace-explorer")
                    .ghost()
                    .small()
                    .selected(self.space.sidebar_visible)
                    .toggled(self.space.sidebar_visible)
                    .icon(IconName::PanelLeft)
                    .accessibility_label("Toggle sidebar")
                    .tooltip("Toggle sidebar")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.toggle_sidebar(cx);
                        this.focus_active(window, cx);
                    })),
            )
            .when(show_spaces, |bar| bar.child(self.render_spaces(width, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .when(!self.space.documents.is_empty(), |slot| {
                        slot.child(self.render_tab_bar(width, cx))
                    }),
            )
            .when_some(update_version, |bar, version| {
                bar.child(
                    Button::new("workspace-update")
                        .primary()
                        .xsmall()
                        .icon(IconName::ArrowUp)
                        .when(width >= px(680.), |b| b.label(format!("Update {version}")))
                        .accessibility_label(format!("Install MDpeek {version}"))
                        .tooltip("Install update")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.open_update_dialog(window, cx)),
                        ),
                )
            })
            .when_some(stats, |bar, (words, details)| {
                bar.child(
                    div()
                        .id("document-stats")
                        .text_xs()
                        .px_2()
                        .child(words)
                        .tooltip(move |window, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(details.clone())
                                .build(window, cx)
                        }),
                )
            })
            .when_some(zoom, |bar, zoom| {
                bar.child(
                    Button::new("reset-document-zoom")
                        .ghost()
                        .xsmall()
                        .label(format!("{:.0}%", zoom * 100.))
                        .tooltip("Reset zoom (Ctrl+0)")
                        .accessibility_label(format!("{:.0}%, reset document zoom", zoom * 100.))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.zoom_active(ZoomOperation::Reset, cx);
                        })),
                )
            })
            .when(mode.is_some_and(|m| m != ViewMode::Preview), |bar| {
                bar.child(self.format_menu(cx))
            })
            .when_some(mode, |bar, current| bar.child(self.view_menu(current, cx)))
            .when_some(text_options, |bar, (kind, format)| {
                bar.child(self.text_menu(kind, format, cx))
            })
            .child(self.workspace_menu(!show_spaces, cx))
    }

    fn render_tab_bar(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = width < px(380.);
        let tab_scroll = self.tab_scroll.clone();
        let count = self.space.documents.len();
        let fit_tab = move |width: Pixels| {
            // Reserve the underline variant's gap and scroll once labels get too short.
            let share = width * (1. / count.max(1) as f32) - px(12.);
            share.clamp(px(160.), px(360.)).min(width.max(px(48.)))
        };
        let tab_width = fit_tab(tab_scroll.bounds().size.width);
        let active = self.space.active;
        let tab_item = move |index: usize, count: usize, rtl| {
            if rtl {
                count - 1 - index + usize::from(!compact || count > 1)
            } else {
                index
            }
        };
        let active_item = tab_item(
            active,
            count,
            gpui_kit::base::LayoutDirection::global(cx).is_rtl(),
        );
        let documents = self.space.documents.iter().enumerate().map(|(index, doc)| {
            let document = doc.read(cx);
            let title = document.title();
            let dirty = document.is_dirty();
            let close = Button::new(("close-tab", index))
                .ghost()
                .small()
                .when(compact, |button| button.xsmall())
                .icon(IconName::Close)
                .accessibility_label(format!("Close {title}"))
                .tooltip(format!("Close {title}"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close_tab(index, window, cx);
                }));
            Tab::new()
                .ps(px(8.), cx)
                .pe(px(2.), cx)
                .gap_1()
                .when(dirty, |tab| {
                    tab.prefix(
                        div()
                            .size(px(6.))
                            .when(!compact, |dot| dot.mx_1())
                            .rounded_full()
                            .bg(cx.theme().warning),
                    )
                })
                .aria_label(if dirty {
                    format!("{title}, modified")
                } else {
                    title.to_string()
                })
                .label(title)
                .suffix(close)
        });
        let tabs = TabBar::new("documents")
            .underline()
            .w_full()
            .min_w_0()
            .small()
            .menu(count > 1)
            .max_width(tab_width)
            .track_scroll(&self.tab_scroll)
            .selected_index(active)
            .on_click(cx.listener(|this, index: &usize, window, cx| {
                this.select_tab(*index, window, cx);
            }))
            .children(documents)
            .when(!compact, |tabs| {
                tabs.suffix(
                    Button::new("new-tab")
                        .ghost()
                        .xsmall()
                        .icon(IconName::Plus)
                        .accessibility_label("New tab menu")
                        .tooltip("New note or Excalidraw drawing")
                        .dropdown_menu(|menu, _, _| Self::new_tab_menu(menu)),
                )
            });
        let owner = cx.weak_entity();
        let clicked = Rc::new(Cell::new(None));
        let pointer = clicked.clone();
        div()
            .id("document-tab-strip")
            .w_full()
            .relative()
            .on_mouse_down(MouseButton::Right, move |event, _, _| {
                clicked.set(Some(event.position))
            })
            .child(tabs)
            .on_prepaint(move |_, window, _| {
                if fit_tab(tab_scroll.bounds().size.width) != tab_width {
                    tab_scroll.scroll_to_item(active_item);
                    let view = window.current_view();
                    window.on_next_frame(move |_, cx| cx.notify(view));
                }
            })
            .context_menu(move |menu, window, cx| {
                let Some(app) = owner.upgrade() else {
                    return menu;
                };
                let app = app.read(cx);
                let scroll = &app.tab_scroll;
                let point = pointer.take().unwrap_or_else(|| window.mouse_position());
                let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();
                let count = app.space.documents.len();
                let index = scroll
                    .bounds()
                    .contains(&point)
                    .then(|| {
                        (0..count).find(|index| {
                            let item = tab_item(*index, count, rtl);
                            scroll.bounds_for_item(item).is_some_and(|mut bounds| {
                                bounds.origin += scroll.offset();
                                bounds.contains(&point)
                            })
                        })
                    })
                    .flatten();
                match index {
                    Some(index) => app.tab_menu(index, owner.clone(), menu, cx),
                    None => Self::new_tab_menu(menu),
                }
            })
    }

    fn tab_menu(
        &self,
        index: usize,
        owner: WeakEntity<Self>,
        mut menu: PopupMenu,
        cx: &App,
    ) -> PopupMenu {
        let document = self.space.documents[index].clone();
        if let Some(path) = document.read(cx).path.clone() {
            let app = owner.clone();
            let label = if pin_index(&self.pinned_paths, &path).is_some() {
                "Unpin file"
            } else {
                "Pin to sidebar"
            };
            menu = menu
                .item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
                    _ = app.update(cx, |app, cx| app.toggle_pin(path.clone(), window, cx));
                }))
                .separator();
        }
        if document.read(cx).kind == DocumentKind::Markdown {
            let current = document.read(cx).mode();
            for mode in [ViewMode::Edit, ViewMode::Split, ViewMode::Preview] {
                let owner = owner.clone();
                let document = document.clone();
                menu = menu.item(
                    PopupMenuItem::new(mode.label())
                        .checked(current == mode)
                        .on_click(move |_, window, cx| {
                            _ = owner.update(cx, |app, cx| {
                                if let Some(index) =
                                    app.space.documents.iter().position(|tab| tab == &document)
                                {
                                    document.update(cx, |document, cx| document.set_mode(mode, cx));
                                    app.select_tab(index, window, cx);
                                }
                            });
                        }),
                );
            }
            menu = menu.separator();
        }
        menu.item(
            PopupMenuItem::new("Close tab").on_click(move |_, window, cx| {
                _ = owner.update(cx, |app, cx| {
                    if let Some(index) = app.space.documents.iter().position(|tab| tab == &document)
                    {
                        app.close_tab(index, window, cx);
                    }
                });
            }),
        )
    }

    fn sidebar_width(width: Pixels) -> Pixels {
        (width * 0.27).clamp(px(104.), px(224.))
    }

    pub(crate) fn workspace_width(&self, width: Pixels) -> Pixels {
        if self.distraction_free() {
            return width;
        }
        let sidebar = if self.space.sidebar_visible {
            Self::sidebar_width(width)
        } else {
            px(0.)
        };
        width - sidebar
    }

    fn render_sidebar(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.space.root_dir.as_ref().map(|path| {
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
        });

        v_flex()
            .w(Self::sidebar_width(width))
            .border_e(px(1.), cx)
            .border_color(cx.theme().sidebar_border)
            .flex_none()
            .min_h_0()
            .h_full()
            .pt_1()
            .text_color(cx.theme().sidebar_foreground)
            .child(
                h_flex()
                    .h_9()
                    .gap_1()
                    .flex_none()
                    .px_3()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().muted_foreground)
                            .child(if self.pinned_paths.is_empty() {
                                "Explorer"
                            } else {
                                "Pinned"
                            }),
                    )
                    .child(
                        Button::new("open-folder")
                            .ghost()
                            .small()
                            .icon(IconName::FolderOpen)
                            .accessibility_label("Open folder")
                            .tooltip("Open folder (Ctrl+Shift+E)")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_folder_action(window, cx);
                            })),
                    ),
            )
            .when(!self.pinned_paths.is_empty(), |sidebar| {
                sidebar.child(
                    v_flex()
                        .h(px(28. * self.pinned_paths.len() as f32 + 8.))
                        .max_h(relative(0.28))
                        .flex_none()
                        .overflow_y_scrollbar()
                        .px_2()
                        .pb_2()
                        .children(self.pinned_paths.iter().cloned().enumerate().map(
                            |(index, path)| {
                                let remove = path.clone();
                                let name = path
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                h_flex()
                                    .flex_none()
                                    .child(
                                        Button::new(("pinned", index))
                                            .ghost()
                                            .h_7()
                                            .small()
                                            .flex_1()
                                            .min_w_0()
                                            .justify_start()
                                            .tooltip(path.display().to_string())
                                            .accessibility_label(name.clone())
                                            .child(div().w_full().min_w_0().truncate().child(name))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.open_path(path.clone(), window, cx)
                                            })),
                                    )
                                    .child(
                                        Button::new(("unpin", index))
                                            .ghost()
                                            .xsmall()
                                            .icon(gpui_kit::assets::IconName::Pin)
                                            .text_color(cx.theme().primary)
                                            .tooltip("Unpin file")
                                            .accessibility_label("Unpin file")
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.toggle_pin(remove.clone(), window, cx)
                                            })),
                                    )
                            },
                        )),
                )
            })
            .map(|sidebar| match title {
                Some(title) => sidebar
                    .child(
                        h_flex()
                            .h_8()
                            .px_3()
                            .gap_2()
                            .min_w_0()
                            .flex_none()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(
                                Icon::new(IconName::Folder)
                                    .small()
                                    .flex_none()
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(div().min_w_0().truncate().child(title)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .child(self.render_file_tree(cx)),
                    ),
                None => sidebar.when(
                    self.pinned_paths.is_empty() && self.active_document().is_none(),
                    |sidebar| {
                        sidebar.child(
                            div()
                                .px_3()
                                .py_2()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child("Open a folder or pin a file to keep it here."),
                        )
                    },
                ),
            })
            .child(self.render_outline(Self::sidebar_width(width), cx))
    }

    fn render_file_tree(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let root = self.space.root_dir.clone().unwrap_or_default();
        tree(
            &self.tree_state,
            move |index, entry, selected, _window, cx| {
                view.update(cx, |_, cx| {
                    let item = entry.item();
                    let icon = if !entry.is_folder() {
                        IconName::FileText
                    } else if entry.is_expanded() {
                        IconName::FolderOpen
                    } else {
                        IconName::Folder
                    };

                    ListItem::new(index)
                        .w_full()
                        .rounded(cx.theme().radius)
                        .py_1p5()
                        .px_2()
                        .pl(px(10.) * entry.depth().min(5) + px(8.))
                        .text_sm()
                        .accessibility_label(item.label.clone())
                        .when(selected, |row| row.font_weight(FontWeight::SEMIBOLD))
                        .child(
                            h_flex()
                                .w_full()
                                .min_w_0()
                                .gap_2()
                                .child(Icon::new(icon).small().flex_none().text_color(
                                    if selected {
                                        cx.theme().primary
                                    } else {
                                        cx.theme().muted_foreground
                                    },
                                ))
                                .child(div().min_w_0().truncate().child(item.label.clone())),
                        )
                        .on_click(cx.listener({
                            let item = item.clone();
                            let root = root.clone();
                            move |this, _, window, cx| {
                                if item.is_folder() {
                                    return;
                                }
                                let path = resolve_tree_path(&root, item.id.as_str());
                                this.open_path(path, window, cx);
                            }
                        }))
                })
            },
        )
        .px_2()
        .pb_1()
        .h_full()
    }

    fn render_outline(&self, width: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let Some(document) = self.active_document() else {
            return div().into_any_element();
        };
        let active = document.read(cx);
        let (label, empty_message) = match active.kind {
            DocumentKind::Markdown => ("Outline", "No headings or tasks yet"),
            DocumentKind::PlainText => ("Paragraphs", "No paragraphs yet"),
            DocumentKind::Json => ("JSON keys", "No JSON keys to show"),
            _ => return div().into_any_element(),
        };
        let markdown = active.kind == DocumentKind::Markdown;
        let indent = if width < px(150.) { 5. } else { 10. };
        let outline = active.outline(cx);
        let done = outline.completed.len();
        let total = done + outline.tasks.len();
        let showing_done = active.show_completed && done > 0;
        if outline.headings.is_empty() && total == 0 {
            return if self.space.root_dir.is_none() {
                v_flex()
                    .w_full()
                    .gap_1()
                    .px_3()
                    .py_2()
                    .border_t_1()
                    .border_color(cx.theme().sidebar_border)
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(label))
                    .child(empty_message)
                    .into_any_element()
            } else {
                div().into_any_element()
            };
        }
        v_flex()
            .w_full()
            .when(self.space.root_dir.is_some(), |outline| {
                outline.flex_none().max_h(relative(0.45))
            })
            .when(self.space.root_dir.is_none(), |outline| {
                outline.flex_1().min_h_0()
            })
            .overflow_hidden()
            .pt_1()
            .border_t_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                v_flex()
                    .flex_1()
                    .overflow_y_scrollbar()
                    .px_2()
                    .pb_2()
                    .children(
                        [
                            (label, &outline.headings, !showing_done, markdown),
                            ("Open tasks", &outline.tasks, !showing_done, false),
                            ("Completed", &outline.completed, showing_done, false),
                        ]
                        .into_iter()
                        .filter(|(_, entries, visible, _)| *visible && !entries.is_empty())
                        .map(|(label, entries, _, headings)| {
                            v_flex()
                                .flex_none()
                                .child(
                                    h_flex()
                                        .px_1()
                                        .py_2()
                                        .justify_between()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(cx.theme().muted_foreground)
                                        .child(div().min_w_0().truncate().child(label))
                                        .child(entries.len().to_string()),
                                )
                                .children(entries.iter().map(|heading| {
                                    let document = document.clone();
                                    let title = heading.title.clone();
                                    let source = heading.source.clone();
                                    Button::new(("outline-heading", source.start))
                                        .ghost()
                                        .small()
                                        .w_full()
                                        .justify_start()
                                        .h_7()
                                        .pl(px(4.
                                            + f32::from(heading.level.saturating_sub(1)) * indent))
                                        .tooltip(title.clone())
                                        .accessibility_label(title.clone())
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .truncate()
                                                .when(headings && heading.level == 1, |text| {
                                                    text.font_weight(FontWeight::SEMIBOLD)
                                                })
                                                .child(title),
                                        )
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            document.update(cx, |document, cx| {
                                                document.reveal_heading(source.clone(), window, cx);
                                            });
                                            this.focus_active(window, cx);
                                        }))
                                }))
                        }),
                    ),
            )
            .when(total > 0, |panel| {
                let toggle = document.clone();
                let copy = document.clone();
                let action = if showing_done {
                    "Back to outline"
                } else if done == 0 {
                    "No completed tasks"
                } else {
                    "Show completed tasks"
                };
                let progress = if showing_done {
                    "Back".to_owned()
                } else if width < px(150.) {
                    format!("{done}/{total}")
                } else {
                    format!("{done} of {total} done")
                };
                panel.child(
                    v_flex()
                        .flex_none()
                        .px_2()
                        .py_2()
                        .border_t_1()
                        .border_color(cx.theme().sidebar_border)
                        .gap_1()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    Button::new("task-progress")
                                        .ghost()
                                        .xsmall()
                                        .min_w_0()
                                        .selected(showing_done)
                                        .toggled(showing_done)
                                        .disabled(done == 0)
                                        .accessibility_label(format!(
                                            "{done} of {total} tasks complete. {action}"
                                        ))
                                        .tooltip(action)
                                        .child(div().truncate().child(progress))
                                        .on_click(cx.listener(move |_, _, _, cx| {
                                            toggle.update(cx, |doc, cx| {
                                                doc.show_completed = !doc.show_completed;
                                                cx.notify();
                                            });
                                            cx.notify();
                                        })),
                                )
                                .when(done < total, |row| {
                                    row.child(
                                        Button::new("copy-open-tasks")
                                            .ghost()
                                            .xsmall()
                                            .icon(IconName::Copy)
                                            .accessibility_label("Copy open tasks as Markdown")
                                            .tooltip("Copy open tasks as Markdown")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let checklist =
                                                    copy.read(cx).outline(cx).open_checklist();
                                                if !checklist.is_empty() {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(checklist),
                                                    );
                                                    this.set_status("Copied open tasks", cx);
                                                }
                                            })),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(2.))
                                .rounded_full()
                                .overflow_hidden()
                                .bg(cx.theme().border)
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(done as f32 / total as f32))
                                        .bg(cx.theme().primary),
                                ),
                        ),
                )
            })
            .into_any_element()
    }

    fn recent_parent_label(&self, path: &StdPath) -> String {
        let Some(parent) = path.parent() else {
            return String::new();
        };
        if let Some(root) = self.space.root_dir.as_deref()
            && let Some(root_name) = root.file_name()
            && let Ok(relative) = parent.strip_prefix(root)
        {
            return PathBuf::from(root_name)
                .join(relative)
                .display()
                .to_string();
        }
        parent
            .file_name()
            .map(|folder| folder.to_string_lossy().into_owned())
            .unwrap_or_else(|| parent.display().to_string())
    }

    fn render_empty_state(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let show_pins = self.welcome_pins && !self.pinned_paths.is_empty();
        let paths = if show_pins {
            &self.pinned_paths
        } else {
            &self.recent_paths
        };
        let files_to_show: Vec<_> = paths
            .iter()
            .filter(|path| path.is_file())
            .take(if show_pins { paths.len() } else { 8 })
            .collect();
        let muted = cx.theme().muted_foreground;
        let narrow = width < px(600.);
        let compact = width < px(400.);
        let show_shortcuts = !compact && (narrow || width >= px(720.));
        let action = |icon: IconName, title: &'static str, keys: &'static str| {
            h_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .child(Icon::new(icon).small().flex_none())
                .child(div().flex_1().min_w_0().text_left().truncate().child(title))
                .when(show_shortcuts, |row| {
                    row.child(div().text_xs().flex_none().child(keys))
                })
        };
        let actions = h_flex()
            .w_full()
            .gap_2()
            .when(narrow, |row| row.flex_col())
            .child(
                Button::new("welcome-new")
                    .primary()
                    .when(narrow, |button| button.w_full())
                    .when(!narrow, |button| button.flex_1().min_w_0())
                    .h_11()
                    .accessibility_label("New note")
                    .tooltip("New note (Ctrl+N)")
                    .child(action(IconName::Plus, "New note", "Ctrl+N"))
                    .on_click(cx.listener(|this, _, window, cx| this.new_tab(window, cx))),
            )
            .child(
                Button::new("welcome-open")
                    .outline()
                    .when(narrow, |button| button.w_full())
                    .when(!narrow, |button| button.flex_1().min_w_0())
                    .h_11()
                    .accessibility_label("Open file")
                    .tooltip("Open file (Ctrl+O)")
                    .child(action(IconName::FileText, "Open file", "Ctrl+O"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_file_action(window, cx))),
            )
            .child(
                Button::new("welcome-folder")
                    .outline()
                    .when(narrow, |button| button.w_full())
                    .when(!narrow, |button| button.flex_1().min_w_0())
                    .h_11()
                    .accessibility_label("Open folder")
                    .tooltip("Open folder (Ctrl+Shift+E)")
                    .child(action(IconName::FolderOpen, "Open folder", "Ctrl+Shift+E"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_folder_action(window, cx)),
                    ),
            );
        let files = v_flex()
            .w_full()
            .child(
                h_flex()
                    .justify_between()
                    .h_10()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .gap_1()
                            .when(self.pinned_paths.is_empty(), |row| {
                                row.child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Recent files"),
                                )
                            })
                            .when(!self.pinned_paths.is_empty(), |row| {
                                row.children([("Recent", false), ("Pinned", true)].into_iter().map(
                                    |(label, pinned)| {
                                        Button::new(if pinned {
                                            "welcome-pinned"
                                        } else {
                                            "welcome-recent"
                                        })
                                        .ghost()
                                        .small()
                                        .label(label)
                                        .selected(show_pins == pinned)
                                        .toggled(show_pins == pinned)
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.welcome_pins = pinned;
                                                cx.notify();
                                            }),
                                        )
                                    },
                                ))
                            }),
                    )
                    .child(
                        Button::new("welcome-quick-open")
                            .ghost()
                            .small()
                            .text_color(muted)
                            .icon(IconName::Search)
                            .accessibility_label("Quick open")
                            .tooltip("Quick open (Ctrl+P)")
                            .when(!compact, |button| button.label("Quick open"))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_quick_open(window, cx)),
                            ),
                    ),
            )
            .when(files_to_show.is_empty(), |section| {
                section.child(
                    div()
                        .py_4()
                        .text_sm()
                        .text_color(muted)
                        .child(if show_pins {
                            "Pinned files are unavailable."
                        } else {
                            "Your recently opened files will appear here."
                        }),
                )
            })
            .children(files_to_show.into_iter().enumerate().map(|(index, path)| {
                let path = path.clone();
                let parent = self.recent_parent_label(&path);
                let title = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                let full_path = path.display().to_string();
                Button::new(("recent-file", index))
                    .ghost()
                    .w_full()
                    .h(if compact { px(56.) } else { px(46.) })
                    .px_2()
                    .tooltip(full_path.clone())
                    .accessibility_label(full_path)
                    .child(
                        h_flex()
                            .w_full()
                            .min_w_0()
                            .gap_3()
                            .child(
                                Icon::new(IconName::FileText)
                                    .small()
                                    .flex_none()
                                    .text_color(muted),
                            )
                            .child(
                                h_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .text_left()
                                    .when(compact, |row| row.flex_col().items_start())
                                    .when(!compact, |row| row.gap_4())
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .when(!compact, |name| name.flex_1())
                                            .when(compact, |name| name.w_full())
                                            .text_size(px(15.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .when(!compact, |folder| folder.max_w(relative(0.38)))
                                            .when(compact, |folder| folder.w_full())
                                            .text_sm()
                                            .text_color(muted)
                                            .child(parent),
                                    ),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_path(path.clone(), window, cx)
                    }))
            }));
        let more = h_flex()
            .w_full()
            .flex_wrap()
            .gap_2()
            .pt_3()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                Button::new("welcome-template")
                    .ghost()
                    .small()
                    .text_color(muted)
                    .icon(IconName::FileText)
                    .label("From template")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_template_picker(window, cx)),
                    ),
            )
            .child(
                Button::new("welcome-drawing")
                    .ghost()
                    .small()
                    .text_color(muted)
                    .icon(gpui_kit::assets::IconName::Shapes)
                    .label("New Excalidraw")
                    .on_click(cx.listener(|this, _, window, cx| this.new_drawing(window, cx))),
            )
            .child(
                Button::new("welcome-commands")
                    .ghost()
                    .small()
                    .text_color(muted)
                    .label("Commands")
                    .tooltip("Command palette (Ctrl+Alt+P)")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.open_command_palette(window, cx)),
                    ),
            );
        div()
            .id("welcome")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                v_flex()
                    .w_full()
                    .min_h_full()
                    .justify_center()
                    .px(if narrow { px(16.) } else { px(36.) })
                    .py_6()
                    .child(
                        v_flex()
                            .mx_auto()
                            .w_full()
                            .max_w(px(680.))
                            .flex_none()
                            .gap_6()
                            .child(
                                h_flex()
                                    .gap_3()
                                    .child(img(LOGO.clone()).size(px(40.)).flex_none())
                                    .child(
                                        div()
                                            .text_size(px(30.))
                                            .line_height(relative(1.2))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("MDpeek"),
                                    ),
                            )
                            .child(actions)
                            .child(files)
                            .child(more),
                    ),
            )
    }

    fn render_status_message(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let message = self.status_message.clone().unwrap_or_default();
        h_flex()
            .w_full()
            .pl_3()
            .pr_1()
            .py_1()
            .flex_none()
            .text_xs()
            .border_t_1()
            .border_color(cx.theme().border)
            .text_color(cx.theme().muted_foreground)
            .bg(cx.theme().title_bar)
            .child(div().flex_1().min_w_0().truncate().child(message))
            .child(
                Button::new("dismiss-status")
                    .ghost()
                    .xsmall()
                    .icon(IconName::Close)
                    .tooltip("Dismiss")
                    .accessibility_label("Dismiss message")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.clear_status(cx);
                        this.focus_active(window, cx);
                    })),
            )
    }
}

fn table_operation_button(
    id: impl Into<ElementId>,
    label: &'static str,
    owner: WeakEntity<Mdpeek>,
    table: MarkdownTable,
    inputs: Vec<Vec<Entity<InputState>>>,
    operation: TableOperation,
) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .label(label)
        .on_click(move |_, window, cx| {
            perform_table_operation(
                owner.clone(),
                table.clone(),
                inputs.clone(),
                operation,
                window,
                cx,
            );
        })
}

fn perform_table_operation(
    owner: WeakEntity<Mdpeek>,
    table: MarkdownTable,
    inputs: Vec<Vec<Entity<InputState>>>,
    operation: TableOperation,
    window: &mut Window,
    cx: &mut App,
) {
    let reopen = operation.reopens_editor();
    let reopen_owner = owner.clone();
    _ = owner.update(cx, |this, cx| {
        let rows = this.read_table_inputs(&inputs, cx);
        this.apply_table_edit(table, rows, operation, window, cx);
    });
    window.close_dialog(cx);
    if reopen {
        window.defer(cx, move |window, cx| {
            _ = reopen_owner.update(cx, |this, cx| {
                this.open_table_editor(window, cx);
            });
        });
    }
}

fn percent_encode_file_path(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'.' | b'_' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn file_uri_for_directory(path: &StdPath) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let prefix = if raw.starts_with('/') {
        "file://"
    } else {
        "file:///"
    };
    let mut uri = format!("{prefix}{}", percent_encode_file_path(&raw));
    if !uri.ends_with('/') {
        uri.push('/');
    }
    uri
}

fn write_browser_preview(html: &str) -> std::io::Result<PathBuf> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    for attempt in 0..100 {
        let directory = std::env::temp_dir().join(format!(
            "mdpeek-preview-{}-{nonce}-{attempt}",
            std::process::id()
        ));
        match std::fs::create_dir(&directory) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt as _;
                    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700))?;
                }
                let path = directory.join("preview.html");
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt as _;
                    options.mode(0o600);
                }
                let mut file = options.open(&path)?;
                file.write_all(html.as_bytes())?;
                file.sync_all()?;
                return Ok(path);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "could not allocate a private browser preview directory",
    ))
}

impl Focusable for Mdpeek {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Mdpeek {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let height = window.viewport_size().height;
        let active_document = self.active_document();
        let drawing = active_document
            .as_ref()
            .and_then(|doc| doc.read(cx).drawing.clone());
        if self.visible_drawing != drawing
            && let Some(previous) = std::mem::replace(&mut self.visible_drawing, drawing)
        {
            previous.update(cx, |drawing, cx| drawing.suspend(cx));
        }
        let active_pdf = active_document
            .as_ref()
            .and_then(|document| document.read(cx).pdf());
        if self.visible_pdf != active_pdf
            && let Some(previous) = std::mem::replace(&mut self.visible_pdf, active_pdf)
        {
            let owner = cx.weak_entity();
            window.defer(cx, move |window, cx| {
                if owner
                    .upgrade()
                    .is_some_and(|app| app.read(cx).visible_pdf.as_ref() != Some(&previous))
                {
                    previous.update(cx, |pdf, cx| pdf.suspend(window, cx));
                }
            });
        }
        let workspace_width = self.workspace_width(width);
        let bare = self.distraction_free();
        let tab_layout = (width, self.space.active, self.space.documents.len());
        if !bare && self.tab_layout != Some(tab_layout) {
            self.tab_layout = Some(tab_layout);
            self.tab_scroll.scroll_to_item(self.space.active);
        }
        v_flex()
            .id("mdpeek-root")
            .key_context("Mdpeek")
            .track_focus(&self.focus_handle)
            .when(bare, |this| {
                this.capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        this.exit_distraction_free(window, cx);
                        cx.stop_propagation();
                    }
                }))
            })
            .size_full()
            .bg(cx.theme().sidebar)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(|this, _: &NewTab, window, cx| {
                this.new_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NewDrawing, window, cx| {
                this.new_drawing(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenFile, window, cx| {
                this.open_file_action(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateBack, window, cx| {
                this.navigate_history(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &NavigateForward, window, cx| {
                this.navigate_history(false, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
                this.zoom_active(ZoomOperation::In, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
                this.zoom_active(ZoomOperation::Out, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomReset, _, cx| {
                this.zoom_active(ZoomOperation::Reset, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.open_settings(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenFolder, window, cx| {
                this.open_folder_action(window, cx);
            }))
            .on_action(cx.listener(|this, _: &QuickOpen, window, cx| {
                this.open_quick_open(window, cx);
            }))
            .on_action(cx.listener(|this, _: &WorkspaceSearch, window, cx| {
                this.open_workspace_search(window, cx);
            }))
            .on_action(cx.listener(|this, _: &WorkspaceReplace, window, cx| {
                this.open_workspace_replace(window, cx);
            }))
            .on_action(cx.listener(|this, _: &WorkspaceTasks, window, cx| {
                this.open_task_inbox(window, cx);
            }))
            .on_action(cx.listener(|this, _: &FindBacklinks, window, cx| {
                this.open_backlinks(window, cx);
            }))
            .on_action(cx.listener(|this, _: &GoToLine, window, cx| {
                this.open_go_to_line(window, cx);
            }))
            .on_action(cx.listener(|this, _: &DuplicateLines, window, cx| {
                this.apply_line_operation(EditorLineOperation::Duplicate, window, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveLinesUp, window, cx| {
                this.apply_line_operation(EditorLineOperation::MoveUp, window, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveLinesDown, window, cx| {
                this.apply_line_operation(EditorLineOperation::MoveDown, window, cx);
            }))
            .on_action(cx.listener(|this, _: &JoinLines, window, cx| {
                this.apply_line_operation(EditorLineOperation::Join, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ItalicSelection, window, cx| {
                this.apply_markdown_format(
                    crate::editor_format::FormatOperation::Italic,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &InlineCodeSelection, window, cx| {
                this.apply_markdown_format(
                    crate::editor_format::FormatOperation::InlineCode,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &LinkSelection, window, cx| {
                this.apply_markdown_format(crate::editor_format::FormatOperation::Link, window, cx);
            }))
            .on_action(cx.listener(|this, _: &StrikethroughSelection, window, cx| {
                this.apply_markdown_format(
                    crate::editor_format::FormatOperation::Strikethrough,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &QuoteSelection, window, cx| {
                this.apply_markdown_format(
                    crate::editor_format::FormatOperation::Quote,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &SortLinesAscending, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::SortAscending,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &SortLinesDescending, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::SortDescending,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &UppercaseSelection, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::Uppercase,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &LowercaseSelection, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::Lowercase,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &TitleCaseSelection, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::TitleCase,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &ToggleCaseSelection, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::ToggleCase,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &InsertToc, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::InsertToc,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &InsertDate, window, cx| {
                this.apply_text_transform(
                    crate::text_transform::TransformOperation::InsertDate,
                    window,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &DailyNote, window, cx| {
                this.open_daily_note(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CheckLinks, _, cx| {
                this.check_links(cx);
            }))
            .on_action(cx.listener(|this, _: &CommandPalette, window, cx| {
                this.open_command_palette(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SnippetPicker, window, cx| {
                this.open_snippet_picker(window, cx);
            }))
            .on_action(cx.listener(|this, _: &EditTable, window, cx| {
                this.open_table_editor(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleReading, window, cx| {
                this.toggle_distraction_free(ViewMode::Preview, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleFocus, window, cx| {
                this.toggle_distraction_free(ViewMode::Edit, window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleTypewriter, window, cx| {
                this.toggle_typewriter_mode(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleTerminal, window, cx| {
                this.toggle_terminal(window, cx);
            }))
            .on_action(cx.listener(|this, _: &Save, window, cx| {
                this.save_active(window, cx);
            }))
            .on_action(cx.listener(|this, _: &SaveAs, window, cx| {
                this.save_active_as(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, window, cx| {
                this.close_active_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseOtherTabs, window, cx| {
                this.close_other_tabs(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseTabsToRight, window, cx| {
                this.close_tabs_to_right(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseAllTabs, window, cx| {
                this.close_all_tabs(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleEdit, window, cx| {
                this.toggle_edit(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, window, cx| {
                this.toggle_sidebar_or_bold(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
                this.toggle_theme(cx);
            }))
            .on_action(cx.listener(|this, _: &ReloadFile, window, cx| {
                this.reload_active(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ReopenClosedTab, window, cx| {
                this.reopen_closed_tab(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ExportHtml, window, cx| {
                this.export_active_html(window, cx);
            }))
            .on_action(cx.listener(|this, _: &CopyHtml, _, cx| {
                this.copy_active_html(cx);
            }))
            .on_action(cx.listener(|this, _: &CopyPlainText, _, cx| {
                this.copy_active_plain_text(cx);
            }))
            .on_action(cx.listener(|this, _: &OpenInBrowser, _, cx| {
                this.open_active_in_browser(cx);
            }))
            .on_action(cx.listener(|this, _: &ExportText, window, cx| {
                this.export_active_text(window, cx);
            }))
            .on_action(cx.listener(|this, _: &ExportPdf, window, cx| {
                this.export_active_pdf(window, cx);
            }))
            .on_action(cx.listener(|this, _: &NextTab, window, cx| {
                this.step_tab(1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &PreviousTab, window, cx| {
                this.step_tab(-1, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Quit, window, cx| {
                this.quit_requested(window, cx);
            }))
            .child(gpui_kit::base::TextSelectionLayer)
            .when(!bare, |this| this.child(self.render_header(width, cx)))
            .when_some(self.focus_session, |root, session| {
                let action = if session.target == ViewMode::Edit {
                    "Exit focus"
                } else {
                    "Exit reading"
                };
                root.child(
                    h_flex()
                        .w_full()
                        .h_8()
                        .flex_none()
                        .justify_end()
                        .px_2()
                        .bg(cx.theme().background)
                        .text_color(cx.theme().muted_foreground)
                        .child(
                            Button::new("exit-distraction-free")
                                .ghost()
                                .xsmall()
                                .label("Esc")
                                .icon(IconName::Close)
                                .tooltip(action)
                                .accessibility_label(action)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.exit_distraction_free(window, cx)
                                })),
                        ),
                )
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .when(self.space.sidebar_visible && !bare, |this| {
                        this.child(self.render_sidebar(width, cx))
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .h_full()
                            .child(
                                div()
                                    .w_full()
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_hidden()
                                    .bg(cx.theme().background)
                                    .map(|surface| match active_document {
                                        Some(document) => surface.child(document),
                                        None => surface
                                            .child(self.render_empty_state(workspace_width, cx)),
                                    }),
                            )
                            .when(!bare && self.space.terminal.visible, |workspace| {
                                workspace.child(self.render_terminal(height, cx))
                            }),
                    ),
            )
            .when(!bare && self.status_message.is_some(), |this| {
                this.child(self.render_status_message(cx))
            })
    }
}

#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod annotation;
mod app;
mod assistant;
mod completion;
mod desktop;
mod detach;
mod dialogs;
mod dictionaries;
mod document;
mod drawing;
mod drawing_agent;
mod drawing_view;
mod editor_format;
mod editor_ops;
mod export;
mod history;
mod links;
mod markdown_editing;
mod math;
mod mermaid;
mod pdf;
mod pdf_view;
mod search_index;
mod settings;
mod spreadsheet;
mod table;
mod templates;
mod terminal;
mod terminal_panel;
mod text_file;
mod text_transform;
mod updater;
mod workspace;
mod workspace_tools;

use app::{
    CheckLinks, CloseTab, CommandPalette, DailyNote, DuplicateLines, EditTable, ExportHtml,
    ExportPdf, ExportText, GoToLine, InlineCodeSelection, ItalicSelection, JoinLines,
    LinkSelection, Mdpeek, MoveLinesDown, MoveLinesUp, NavigateBack, NavigateForward, NewTab,
    NextTab, OpenFile, OpenFolder, OpenSettings, PreviousTab, QuickOpen, Quit, QuoteSelection,
    ReloadFile, ReopenClosedTab, Save, SaveAs, SnippetPicker, StrikethroughSelection, ToggleEdit,
    ToggleFocus, ToggleReading, ToggleSidebar, ToggleTerminal, ToggleTheme, ToggleTypewriter,
    WorkspaceReplace, WorkspaceSearch, ZoomIn, ZoomOut, ZoomReset,
};
use gpui_kit::*;

gpui_kit::assets::icon_assets!(
    NoteIcons,
    [
        Pin,
        Shapes,
        Bold,
        Italic,
        Strikethrough,
        Code,
        Link,
        SquareCheck,
        List,
        ListOrdered,
        Quote,
        Table,
        SquareCode
    ]
);

struct AppAssets;
impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if let Some(icon) = NoteIcons.load(path)? {
            return Ok(Some(icon));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut assets = gpui_kit::assets::Assets.list(path)?;
        assets.extend(NoteIcons.list(path)?);
        assets.sort();
        assets.dedup();
        Ok(assets)
    }
}

fn main() {
    if let Some(mode @ ("--draw" | "--draw-mcp")) = std::env::args_os()
        .nth(1)
        .as_deref()
        .and_then(|s| s.to_str())
    {
        if let Err(error) = drawing_agent::run(mode == "--draw-mcp") {
            eprintln!("{error:#}");
            std::process::exit(1);
        }
        return;
    }
    if !std::env::args_os().any(|arg| arg == "--classic") {
        if let Err(error) = desktop::run() {
            eprintln!("Cannot initialize the web interface: {error}");
        } else {
            return;
        }
    }
    gpui_kit::application().with_assets(AppAssets).run(|cx| {
        gpui_kit::init(cx);
        let editor = Some("Mdpeek && !TerminalPane");
        cx.bind_keys([
            KeyBinding::new("ctrl-n", NewTab, editor),
            KeyBinding::new("ctrl-t", NewTab, editor),
            KeyBinding::new("ctrl-o", OpenFile, editor),
            KeyBinding::new("alt-left", NavigateBack, editor),
            KeyBinding::new("alt-right", NavigateForward, editor),
            KeyBinding::new("ctrl-=", ZoomIn, editor),
            KeyBinding::new("ctrl-+", ZoomIn, editor),
            KeyBinding::new("ctrl-shift-=", ZoomIn, editor),
            KeyBinding::new("ctrl--", ZoomOut, editor),
            KeyBinding::new("ctrl-_", ZoomOut, editor),
            KeyBinding::new("ctrl-0", ZoomReset, editor),
            KeyBinding::new("ctrl-,", OpenSettings, editor),
            KeyBinding::new("ctrl-p", QuickOpen, editor),
            KeyBinding::new("ctrl-f", WorkspaceSearch, editor),
            KeyBinding::new("ctrl-shift-f", WorkspaceSearch, editor),
            KeyBinding::new("ctrl-shift-r", WorkspaceReplace, editor),
            KeyBinding::new("ctrl-shift-d", DailyNote, editor),
            KeyBinding::new("ctrl-shift-s", SnippetPicker, editor),
            KeyBinding::new("ctrl-alt-i", CheckLinks, editor),
            KeyBinding::new("ctrl-alt-m", EditTable, editor),
            KeyBinding::new("ctrl-g", GoToLine, editor),
            KeyBinding::new("ctrl-d", DuplicateLines, editor),
            KeyBinding::new("ctrl-i", ItalicSelection, editor),
            KeyBinding::new("ctrl-`", InlineCodeSelection, editor),
            KeyBinding::new("ctrl-k", LinkSelection, editor),
            KeyBinding::new("ctrl-shift-x", StrikethroughSelection, editor),
            KeyBinding::new("ctrl->", QuoteSelection, editor),
            KeyBinding::new("alt-up", MoveLinesUp, editor),
            KeyBinding::new("alt-down", MoveLinesDown, editor),
            KeyBinding::new("ctrl-j", JoinLines, editor),
            KeyBinding::new("ctrl-alt-p", CommandPalette, Some("Mdpeek")),
            KeyBinding::new("f11", ToggleReading, editor),
            KeyBinding::new("ctrl-shift-enter", ToggleFocus, editor),
            KeyBinding::new(
                if cfg!(target_os = "macos") {
                    "ctrl-cmd-t"
                } else {
                    "alt-shift-t"
                },
                ToggleTypewriter,
                editor,
            ),
            KeyBinding::new("ctrl-shift-e", OpenFolder, editor),
            KeyBinding::new("ctrl-s", Save, editor),
            KeyBinding::new("ctrl-alt-s", SaveAs, editor),
            KeyBinding::new("ctrl-w", CloseTab, editor),
            KeyBinding::new("ctrl-f4", CloseTab, editor),
            KeyBinding::new("ctrl-e", ToggleEdit, editor),
            KeyBinding::new("ctrl-b", ToggleSidebar, editor),
            KeyBinding::new("ctrl-shift-l", ToggleTheme, editor),
            KeyBinding::new("ctrl-r", ReloadFile, editor),
            KeyBinding::new("ctrl-alt-t", ReopenClosedTab, editor),
            KeyBinding::new("ctrl-shift-h", ExportHtml, editor),
            KeyBinding::new("ctrl-shift-t", ExportText, editor),
            KeyBinding::new("ctrl-shift-p", ExportPdf, editor),
            KeyBinding::new("ctrl-tab", NextTab, editor),
            KeyBinding::new("ctrl-shift-tab", PreviousTab, editor),
            KeyBinding::new("ctrl-pagedown", NextTab, editor),
            KeyBinding::new("ctrl-pageup", PreviousTab, editor),
            KeyBinding::new("ctrl-q", Quit, editor),
            KeyBinding::new("ctrl-shift-`", ToggleTerminal, Some("Mdpeek")),
            // Windows GPUI emits a tilde and clears Shift for this key.
            KeyBinding::new("ctrl-~", ToggleTerminal, Some("Mdpeek")),
            KeyBinding::new("alt-f4", Quit, Some("Mdpeek")),
        ]);

        let current_dir = std::env::current_dir().ok();
        let initial_paths = std::env::args_os()
            .skip(1)
            .map(std::path::PathBuf::from)
            .filter(|path| path.exists())
            .map(|path| {
                if path.is_absolute() {
                    path
                } else if let Some(current_dir) = &current_dir {
                    current_dir.join(path)
                } else {
                    path
                }
            })
            .collect::<Vec<_>>();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("MDpeek".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(300.), px(260.))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            Mdpeek::view(window, cx, &initial_paths)
        })
        .detach_and_log_err(cx);
    });
}

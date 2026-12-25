use std::{
    ops::Range,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[cfg(unix)]
use std::os::fd::{AsRawFd as _, RawFd};

use alacritty_terminal::{
    event::{Event, EventListener, WindowSize},
    event_loop::{EventLoop, EventLoopSender, Msg},
    grid::{Dimensions, Scroll},
    index::{Column, Line, Point as CellPoint, Side},
    selection::{Selection, SelectionType},
    sync::FairMutex,
    term::{Config, Term, TermMode, cell::Flags, color::COUNT},
    tty,
    vte::ansi::{Color, CursorShape, NamedColor, Rgb},
};
use gpui_kit::{
    component::{ActiveTheme as _, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};

const FONT_SIZE: Pixels = px(13.);
const LINE_HEIGHT: Pixels = px(18.);
const BACKGROUND: u32 = 0x15191f;
const FOREGROUND: u32 = 0xdce2ea;
const ANSI: [u32; 16] = [
    0x555e6c, 0xf08086, 0x90cf91, 0xe2bf79, 0x83b6f4, 0xcfa4ed, 0x7bc9d0, 0xdce2ea, 0x7c8898,
    0xffa0a3, 0xabe1ac, 0xffd896, 0xa4caff, 0xe2bfff, 0x9ee3eb, 0xffffff,
];
const CWD_PREFIX: &str = "mdpeek:cwd:";

struct TerminalEvents {
    repaint: async_channel::Sender<()>,
    sender: Mutex<Option<EventLoopSender>>,
    dimensions: Mutex<WindowSize>,
    cwd: Mutex<PathBuf>,
    exited: AtomicBool,
}

#[derive(Clone)]
struct EventProxy(Arc<TerminalEvents>);

impl EventListener for EventProxy {
    fn send_event(&self, event: Event) {
        let state = &self.0;
        let reply = match event {
            Event::PtyWrite(text) => Some(text),
            Event::ColorRequest(index, format) => {
                let [_, r, g, b] = palette(index).to_be_bytes();
                Some(format(Rgb { r, g, b }))
            }
            Event::TextAreaSizeRequest(format) => Some(format(*state.dimensions.lock().unwrap())),
            Event::Title(title) => {
                if let Some(path) = title.strip_prefix(CWD_PREFIX) {
                    let path = PathBuf::from(path);
                    if local_cwd(&path) {
                        *state.cwd.lock().unwrap() = path;
                    }
                }
                None
            }
            Event::Exit => {
                state.exited.store(true, Ordering::Relaxed);
                let _ = state.repaint.try_send(());
                None
            }
            Event::Wakeup | Event::CursorBlinkingChange => {
                let _ = state.repaint.try_send(());
                None
            }
            // The shell may respond to terminal queries, but clipboard access
            // requires an explicit copy or paste gesture in the application.
            _ => None,
        };
        if let Some(reply) = reply
            && let Some(sender) = state.sender.lock().unwrap().as_ref()
        {
            let _ = sender.send(Msg::Input(reply.into_bytes().into()));
        }
    }
}

#[derive(Clone, Copy)]
struct GridSize(WindowSize);

impl Dimensions for GridSize {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        self.0.num_lines.into()
    }

    fn columns(&self) -> usize {
        self.0.num_cols.into()
    }
}

impl GridSize {
    fn fit(bounds: Bounds<Pixels>, cell_width: Pixels) -> Self {
        Self(WindowSize {
            num_lines: (bounds.size.height / LINE_HEIGHT).floor().clamp(1., 400.) as u16,
            num_cols: (bounds.size.width / cell_width).floor().clamp(2., 600.) as u16,
            cell_width: f32::from(cell_width).round() as u16,
            cell_height: f32::from(LINE_HEIGHT) as u16,
        })
    }

    fn matches(self, other: Self) -> bool {
        let a = self.0;
        let b = other.0;
        (a.num_lines, a.num_cols, a.cell_width, a.cell_height)
            == (b.num_lines, b.num_cols, b.cell_width, b.cell_height)
    }
}

type Terminal = Arc<FairMutex<Term<EventProxy>>>;

struct ShellSession {
    events: EventProxy,
    #[cfg(unix)]
    pid: u32,
    #[cfg(unix)]
    pty_fd: RawFd,
}

impl ShellSession {
    fn start(
        term: Terminal,
        events: EventProxy,
        cwd: PathBuf,
        size: GridSize,
    ) -> std::io::Result<Self> {
        let options = tty::Options {
            working_directory: cwd
                .is_dir()
                .then_some(cwd)
                .or_else(|| std::env::home_dir().filter(|home| home.is_dir())),
            drain_on_exit: true,
            env: [
                ("TERM".into(), "xterm-256color".into()),
                ("COLORTERM".into(), "truecolor".into()),
            ]
            .into(),
            #[cfg(windows)]
            shell: Some(powershell()),
            #[cfg(not(windows))]
            shell: None,
            #[cfg(windows)]
            escape_args: true,
        };
        let pty = tty::new(&options, size.0, 0)?;
        #[cfg(unix)]
        let pid = pty.child().id();
        #[cfg(unix)]
        let pty_fd = pty.file().as_raw_fd();
        let event_loop = EventLoop::new(term, events.clone(), pty, true, false)?;
        *events.0.sender.lock().unwrap() = Some(event_loop.channel());
        event_loop.spawn();
        Ok(Self {
            events,
            #[cfg(unix)]
            pid,
            #[cfg(unix)]
            pty_fd,
        })
    }
}

#[cfg(windows)]
fn powershell() -> tty::Shell {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let path = root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut args = vec!["-NoLogo".into()];
    if cfg!(test) {
        args.push("-NoProfile".into());
    }
    args.extend([
        "-NoExit".into(),
        "-Command".into(),
        POWERSHELL_PROMPT.into(),
    ]);
    tty::Shell::new(format!("\"{}\"", path.display()), args)
}

fn local_cwd(path: &std::path::Path) -> bool {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        path.is_absolute()
            && matches!(
                path.components().next(),
                Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
            )
    }
    #[cfg(not(windows))]
    path.is_absolute()
}

#[cfg(target_os = "linux")]
fn process_cwd(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
}

#[cfg(target_os = "macos")]
fn process_cwd(pid: u32) -> Option<PathBuf> {
    use std::{ffi::OsStr, mem::size_of, os::unix::ffi::OsStrExt as _, slice};

    let mut info = unsafe { std::mem::zeroed::<libc::proc_vnodepathinfo>() };
    let size = size_of::<libc::proc_vnodepathinfo>() as libc::c_int;
    // SAFETY: The buffer is writable and sized for PROC_PIDVNODEPATHINFO.
    let written = unsafe {
        libc::proc_pidinfo(
            pid as libc::c_int,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            (&mut info as *mut libc::proc_vnodepathinfo).cast(),
            size,
        )
    };
    if written != size {
        return None;
    }
    // SAFETY: libc stores the path as MAXPATHLEN contiguous bytes behind the nested-array type.
    let bytes = unsafe {
        slice::from_raw_parts(
            info.pvi_cdir.vip_path.as_ptr().cast::<u8>(),
            libc::MAXPATHLEN as usize,
        )
    };
    let end = bytes.iter().position(|&byte| byte == 0)?;
    let path = PathBuf::from(OsStr::from_bytes(&bytes[..end]));
    path.is_absolute().then_some(path)
}

#[cfg(unix)]
fn shell_cwd(pty_fd: RawFd, shell_pid: u32) -> Option<PathBuf> {
    let foreground = unsafe { libc::tcgetpgrp(pty_fd) };
    if foreground > 0
        && let Some(path) = process_cwd(foreground as u32)
    {
        return Some(path);
    }
    process_cwd(shell_pid)
}

#[cfg(windows)]
const POWERSHELL_PROMPT: &str = r#"
$global:MdpeekOriginalPrompt = (Get-Command prompt).ScriptBlock
function global:prompt {
    $original = & $global:MdpeekOriginalPrompt
    $location = $ExecutionContext.SessionState.Path.CurrentLocation
    if ($location.Provider.Name -eq 'FileSystem' -and $location.ProviderPath -match '^[A-Za-z]:\\') {
        [Console]::Write(([string][char]27 + ']2;mdpeek:cwd:' + $location.ProviderPath + [char]7))
    }
    $original
}
"#;

impl Drop for ShellSession {
    fn drop(&mut self) {
        if let Some(sender) = self.events.0.sender.lock().unwrap().take() {
            let _ = sender.send(Msg::Shutdown);
        }
    }
}

enum TerminalState {
    Idle,
    Starting,
    Running(ShellSession),
    Failed(String),
}

enum TerminalInput {
    Keys(String),
    Paste(String),
}

impl TerminalInput {
    fn len(&self) -> usize {
        match self {
            Self::Keys(text) | Self::Paste(text) => text.len(),
        }
    }

    fn into_bytes(self, mode: TermMode) -> Vec<u8> {
        match self {
            Self::Keys(text) => text.into_bytes(),
            Self::Paste(text) => {
                let text = text.replace(['\x1b', '\x03', '\0'], "");
                if mode.contains(TermMode::BRACKETED_PASTE) {
                    format!("\x1b[200~{text}\x1b[201~").into_bytes()
                } else {
                    text.replace("\r\n", "\r").replace('\n', "\r").into_bytes()
                }
            }
        }
    }
}

pub struct TerminalPane {
    focus: FocusHandle,
    initial_cwd: PathBuf,
    terminal: Option<Terminal>,
    state: TerminalState,
    layout: Option<(Bounds<Pixels>, Pixels)>,
    grid_size: Option<GridSize>,
    events: Option<EventProxy>,
    pending_input: Vec<TerminalInput>,
    selecting: bool,
    marked: String,
}

impl TerminalPane {
    pub fn new(initial_cwd: PathBuf, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            initial_cwd,
            terminal: None,
            state: TerminalState::Idle,
            layout: None,
            grid_size: None,
            events: None,
            pending_input: Vec::new(),
            selecting: false,
            marked: String::new(),
        }
    }

    pub fn cwd(&self) -> PathBuf {
        #[cfg(unix)]
        if let TerminalState::Running(session) = &self.state
            && !session.events.0.exited.load(Ordering::Relaxed)
            && let Some(path) = shell_cwd(session.pty_fd, session.pid)
        {
            *session.events.0.cwd.lock().unwrap() = path.clone();
            return path;
        }
        self.events
            .as_ref()
            .map(|events| events.0.cwd.lock().unwrap().clone())
            .unwrap_or_else(|| self.initial_cwd.clone())
    }

    fn set_layout(&mut self, bounds: Bounds<Pixels>, cell_width: Pixels, cx: &mut Context<Self>) {
        self.layout = Some((bounds, cell_width));
        let size = GridSize::fit(bounds, cell_width);
        if let Some(current) = self.grid_size
            && current.matches(size)
        {
            return;
        }
        self.grid_size = Some(size);
        if let Some(term) = &self.terminal {
            term.lock().resize(size);
        }
        if let Some(events) = &self.events {
            *events.0.dimensions.lock().unwrap() = size.0;
            if let Some(sender) = events.0.sender.lock().unwrap().as_ref() {
                let _ = sender.send(Msg::Resize(size.0));
            }
        }
        if matches!(self.state, TerminalState::Idle) {
            self.start(size, cx);
        }
        cx.notify();
    }

    fn start(&mut self, size: GridSize, cx: &mut Context<Self>) {
        let (repaint, output) = async_channel::bounded(1);
        let cwd = self.cwd();
        let events = EventProxy(Arc::new(TerminalEvents {
            repaint,
            sender: Mutex::new(None),
            dimensions: Mutex::new(size.0),
            cwd: Mutex::new(cwd.clone()),
            exited: AtomicBool::new(false),
        }));
        let term = Arc::new(FairMutex::new(Term::new(
            Config::default(),
            &size,
            events.clone(),
        )));
        self.terminal = Some(term.clone());
        self.events = Some(events.clone());
        self.state = TerminalState::Starting;
        let start = cx
            .background_executor()
            .spawn(async move { ShellSession::start(term, events, cwd, size) });
        cx.spawn(async move |this, cx| {
            let session = start.await;
            if this
                .update(cx, |this, cx| {
                    this.state = match session {
                        Ok(session) => TerminalState::Running(session),
                        Err(error) => TerminalState::Failed(error.to_string()),
                    };
                    // A layout update can land before the backend installs its sender.
                    if let (Some(events), Some(current)) = (&this.events, this.grid_size)
                        && !size.matches(current)
                        && let Some(sender) = events.0.sender.lock().unwrap().as_ref()
                    {
                        let _ = sender.send(Msg::Resize(current.0));
                    }
                    let pending = std::mem::take(&mut this.pending_input);
                    if matches!(this.state, TerminalState::Running(_)) {
                        for input in pending {
                            this.send(input, cx);
                        }
                    }
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            while output.recv().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn send(&mut self, input: TerminalInput, cx: &mut Context<Self>) {
        match &self.state {
            TerminalState::Idle | TerminalState::Starting => {
                if self.pending_input.len() < 64 && input.len() <= 16 * 1024 {
                    self.pending_input.push(input);
                }
                return;
            }
            TerminalState::Failed(_) => return,
            TerminalState::Running(session) => {
                let bytes = input.into_bytes(self.mode());
                if let Some(sender) = session.events.0.sender.lock().unwrap().as_ref() {
                    let _ = sender.send(Msg::Input(bytes.into()));
                }
            }
        }
        if let Some(terminal) = &self.terminal {
            let mut terminal = terminal.lock();
            terminal.selection = None;
            terminal.scroll_display(Scroll::Bottom);
        }
        cx.notify();
    }

    fn mode(&self) -> TermMode {
        self.terminal
            .as_ref()
            .map_or(TermMode::empty(), |terminal| *terminal.lock().mode())
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if (modifiers.control && modifiers.shift) || modifiers.platform {
            if key.key == "c" {
                let selected = self
                    .terminal
                    .as_ref()
                    .and_then(|term| term.lock().selection_to_string());
                if let Some(text) = selected {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            } else if key.key == "v"
                && let Some(text) = cx.read_from_clipboard().and_then(|item| item.text())
            {
                self.send(TerminalInput::Paste(text), cx);
            }
            if matches!(key.key.as_str(), "c" | "v") {
                window.prevent_default();
                cx.stop_propagation();
                return;
            }
        }
        if let Some(sequence) = key_sequence(key, self.mode()) {
            self.send(TerminalInput::Keys(sequence), cx);
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    fn select(&mut self, position: Point<Pixels>, start: bool, cx: &mut Context<Self>) {
        let (Some((bounds, width)), Some(terminal)) = (self.layout, &self.terminal) else {
            return;
        };
        let mut terminal = terminal.lock();
        let x = (position.x - bounds.origin.x) / width;
        let y = (position.y - bounds.origin.y) / LINE_HEIGHT;
        let line = (y.floor() as i32).clamp(0, terminal.screen_lines() as i32 - 1);
        let column = (x.floor() as usize).min(terminal.columns() - 1);
        let side = if x >= column as f32 + 0.5 {
            Side::Right
        } else {
            Side::Left
        };
        let point = CellPoint::new(
            Line(line - terminal.grid().display_offset() as i32),
            Column(column),
        );
        if start {
            terminal.selection = Some(Selection::new(SelectionType::Simple, point, side));
            self.selecting = true;
        } else if let Some(selection) = &mut terminal.selection {
            selection.update(point, side);
        }
        cx.notify();
    }
}

impl Focusable for TerminalPane {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for TerminalPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pane = cx.entity();
        let weak = pane.downgrade();
        let text_font = font(cx.theme().mono_font_family.clone());
        let font_id = cx.text_system().resolve_font(&text_font);
        let cell_width = cx
            .text_system()
            .ch_advance(font_id, FONT_SIZE)
            .unwrap_or(px(8.))
            .max(px(1.));
        let status = match &self.state {
            TerminalState::Idle | TerminalState::Starting => Some("Starting shell…".to_owned()),
            TerminalState::Failed(error) => Some(format!("Could not start shell. {error}")),
            TerminalState::Running(session) if session.events.0.exited.load(Ordering::Relaxed) => {
                Some("Shell exited".into())
            }
            TerminalState::Running(_) => None,
        };
        v_flex()
            .id("terminal-pane")
            .key_context("TerminalPane")
            .track_focus(&self.focus)
            .tab_stop(true)
            .size_full()
            .overflow_hidden()
            .p_2()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(FOREGROUND))
            .cursor(CursorStyle::IBeam)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.focus.focus(window, cx);
                    this.select(event.position, true, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.selecting && event.pressed_button == Some(MouseButton::Left) {
                    this.select(event.position, false, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.selecting = false;
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if let Some(terminal) = &this.terminal {
                    let lines = event.delta.pixel_delta(LINE_HEIGHT).y / LINE_HEIGHT;
                    if lines == 0. {
                        return;
                    }
                    let lines = if lines.abs() < 1. {
                        lines.signum() as i32
                    } else {
                        lines as i32
                    };
                    terminal.lock().scroll_display(Scroll::Delta(lines));
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if pane.read(cx).layout != Some((bounds, cell_width)) {
                            let weak = pane.downgrade();
                            window.defer(cx, move |_, cx| {
                                _ = weak
                                    .update(cx, |this, cx| this.set_layout(bounds, cell_width, cx));
                            });
                        }
                    },
                    move |bounds, (), window, cx| {
                        let Some(pane) = weak.upgrade() else { return };
                        let view = pane.read(cx);
                        let focus = view.focus.clone();
                        if let Some(terminal) = view.terminal.clone() {
                            paint_grid(
                                &terminal.lock(),
                                bounds,
                                cell_width,
                                &text_font,
                                focus.is_focused(window),
                                window,
                                cx,
                            );
                        }
                        window.handle_input(&focus, ElementInputHandler::new(bounds, pane), cx);
                    },
                )
                .w_full()
                .flex_1()
                .min_h_0(),
            )
            .when_some(status, |surface, status| {
                surface.child(
                    h_flex()
                        .flex_none()
                        .min_w_0()
                        .overflow_hidden()
                        .gap_2()
                        .text_xs()
                        .child(div().truncate().child(status)),
                )
            })
    }
}

impl EntityInputHandler for TerminalPane {
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        Some(self.marked.clone())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.marked.encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.marked.is_empty()).then(|| 0..self.marked.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked.clear();
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked.clear();
        self.send(TerminalInput::Keys(text.to_owned()), cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked = text.to_owned();
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let width = self.layout?.1;
        let term = self.terminal.as_ref()?.lock();
        let cursor = term.renderable_content().cursor.point;
        let origin = bounds.origin
            + point(
                width * cursor.column.0 as f32,
                LINE_HEIGHT * cursor.line.0.max(0) as f32,
            );
        Some(Bounds::new(origin, size(width, LINE_HEIGHT)))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

fn key_sequence(key: &Keystroke, mode: TermMode) -> Option<String> {
    let modifiers = key.modifiers;
    if modifiers.platform {
        return None;
    }
    let name = key.key.as_str();
    let modifier = 1
        + u8::from(modifiers.shift)
        + 2 * u8::from(modifiers.alt)
        + 4 * u8::from(modifiers.control);
    let cursor = match name {
        "up" => Some('A'),
        "down" => Some('B'),
        "right" => Some('C'),
        "left" => Some('D'),
        "home" => Some('H'),
        "end" => Some('F'),
        _ => None,
    };
    if let Some(final_byte) = cursor {
        return Some(if modifier != 1 {
            format!("\x1b[1;{modifier}{final_byte}")
        } else if mode.contains(TermMode::APP_CURSOR) {
            format!("\x1bO{final_byte}")
        } else {
            format!("\x1b[{final_byte}")
        });
    }
    let numbered = match name {
        "insert" => 2,
        "delete" => 3,
        "pageup" => 5,
        "pagedown" => 6,
        "f5" => 15,
        "f6" => 17,
        "f7" => 18,
        "f8" => 19,
        "f9" => 20,
        "f10" => 21,
        "f11" => 23,
        "f12" => 24,
        _ => 0,
    };
    if numbered != 0 {
        return Some(if modifier == 1 {
            format!("\x1b[{numbered}~")
        } else {
            format!("\x1b[{numbered};{modifier}~")
        });
    }
    let mut sequence = match name {
        "enter" => "\r".into(),
        "backspace" if modifiers.control => "\x08".into(),
        "backspace" => "\x7f".into(),
        "escape" => "\x1b".into(),
        "tab" if modifiers.shift => return Some("\x1b[Z".into()),
        "tab" => "\t".into(),
        "f1" => return Some("\x1bOP".into()),
        "f2" => return Some("\x1bOQ".into()),
        "f3" => return Some("\x1bOR".into()),
        "f4" => return Some("\x1bOS".into()),
        _ if modifiers.control && (!modifiers.alt || key.key_char.is_none()) => {
            let byte = match name.as_bytes() {
                [b'a'..=b'z' | b'A'..=b'Z' | b'['..=b'_'] => name.as_bytes()[0] & 0x1f,
                b"space" | b"@" => 0,
                b"?" => 127,
                _ => return None,
            };
            String::from(char::from(byte))
        }
        _ if modifiers.alt && !modifiers.control && !cfg!(target_os = "macos") => {
            key.key_char.clone().unwrap_or_else(|| key.key.clone())
        }
        // Ordinary text and IME commits are delivered through ElementInputHandler.
        _ => return None,
    };
    if modifiers.alt && !cfg!(target_os = "macos") {
        sequence.insert(0, '\x1b');
    }
    Some(sequence)
}

fn palette(index: usize) -> u32 {
    match index {
        0..=15 => ANSI[index],
        16..=231 => {
            let levels = [0, 95, 135, 175, 215, 255];
            let index = index - 16;
            (levels[index / 36] << 16) | (levels[index / 6 % 6] << 8) | levels[index % 6]
        }
        232..=255 => (8 + (index as u32 - 232) * 10) * 0x010101,
        257 => BACKGROUND,
        _ => FOREGROUND,
    }
}

fn paint_grid(
    terminal: &Term<EventProxy>,
    bounds: Bounds<Pixels>,
    width: Pixels,
    font: &Font,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let content = terminal.renderable_content();
    let selection = content.selection;
    let cursor = content.cursor;
    let offset = content.display_offset as i32;
    let color = |color: Color| match color {
        Color::Spec(color) => u32::from_be_bytes([0, color.r, color.g, color.b]),
        Color::Named(name) => indexed_color(content.colors, name as usize),
        Color::Indexed(index) => indexed_color(content.colors, index.into()),
    };
    let text_style = |flags: Flags, color: u32, len| {
        let mut font = font.clone();
        if flags.contains(Flags::BOLD) {
            font.weight = FontWeight::BOLD;
        }
        if flags.contains(Flags::ITALIC) {
            font.style = FontStyle::Italic;
        }
        TextRun {
            len,
            font,
            color: rgb(color).into(),
            background_color: None,
            underline: flags
                .intersects(Flags::ALL_UNDERLINES)
                .then_some(UnderlineStyle {
                    thickness: px(1.),
                    color: None,
                    wavy: false,
                }),
            strikethrough: None,
        }
    };
    let mut text = String::new();
    let mut run_position = None;
    let mut run_flags = Flags::empty();
    let mut run_color = FOREGROUND;
    let mut run_end = 0;
    let paint_text =
        |text: &mut String, origin, flags, color, window: &mut Window, cx: &mut App| {
            if !text.is_empty() {
                let run = text_style(flags, color, text.len());
                let text = SharedString::from(std::mem::take(text));
                let shaped = window
                    .text_system()
                    .shape_line(text, FONT_SIZE, &[run], Some(width));
                let _ = shaped.paint(origin, LINE_HEIGHT, TextAlign::Left, None, window, cx);
            }
        };
    for cell in content.display_iter {
        let position = cell.point;
        let row = (position.line.0 + offset) as usize;
        let col = position.column.0;
        let origin = bounds.origin + point(width * col as f32, LINE_HEIGHT * row as f32);
        let mut fg = color(cell.fg);
        let mut bg = color(cell.bg);
        if cell.flags.contains(Flags::INVERSE) {
            std::mem::swap(&mut fg, &mut bg);
        }
        if selection.is_some_and(|selection| selection.contains(position)) {
            bg = 0x345477;
            fg = 0xffffff;
        }
        let is_cursor = focused && position == cursor.point && cursor.shape != CursorShape::Hidden;
        if is_cursor && cursor.shape == CursorShape::Block {
            bg = FOREGROUND;
            fg = BACKGROUND;
        }
        if bg != BACKGROUND {
            window.paint_quad(fill(Bounds::new(origin, size(width, LINE_HEIGHT)), rgb(bg)));
        }
        if is_cursor {
            let cursor_bounds = match cursor.shape {
                CursorShape::Beam => Some(Bounds::new(origin, size(px(1.5), LINE_HEIGHT))),
                CursorShape::Underline => Some(Bounds::new(
                    origin + point(px(0.), LINE_HEIGHT - px(2.)),
                    size(width, px(2.)),
                )),
                _ => None,
            };
            if let Some(cursor_bounds) = cursor_bounds {
                window.paint_quad(fill(cursor_bounds, rgb(FOREGROUND)));
            }
        }
        let drawable = !cell
            .flags
            .intersects(Flags::HIDDEN | Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER);
        let standalone = !cell.c.is_ascii()
            || cell.zerowidth().is_some()
            || cell.flags.contains(Flags::WIDE_CHAR);
        if let Some((origin, previous_row)) = run_position
            && (!drawable
                || standalone
                || previous_row != row
                || run_end != col
                || run_flags != cell.flags
                || run_color != fg)
        {
            paint_text(&mut text, origin, run_flags, run_color, window, cx);
            run_position = None;
        }
        if !drawable
            || (run_position.is_none()
                && cell.c == ' '
                && !cell.flags.intersects(Flags::ALL_UNDERLINES))
        {
            continue;
        }
        text.push(cell.c);
        text.extend(cell.zerowidth().into_iter().flatten());
        if standalone {
            // Wide glyphs and font fallback must not shift the next cell.
            paint_text(&mut text, origin, cell.flags, fg, window, cx);
        } else {
            run_position.get_or_insert((origin, row));
            run_flags = cell.flags;
            run_color = fg;
            run_end = col + 1;
        }
    }
    if let Some((origin, _)) = run_position {
        paint_text(&mut text, origin, run_flags, run_color, window, cx);
    }
}

fn indexed_color(colors: &alacritty_terminal::term::color::Colors, index: usize) -> u32 {
    if index < COUNT
        && let Some(Rgb { r, g, b }) = colors[index]
    {
        return u32::from_be_bytes([0, r, g, b]);
    }
    if index == NamedColor::Background as usize {
        BACKGROUND
    } else {
        palette(index)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::shell_cwd;
    use super::{
        Arc, AtomicBool, CellPoint, Column, Config, EventProxy, FairMutex, GridSize, Keystroke,
        Line, Msg, Mutex, Ordering, PathBuf, ShellSession, Term, TermMode, TerminalEvents,
        TerminalInput, WindowSize, key_sequence,
    };

    #[test]
    fn shell_keys_keep_control_and_application_cursor_modes() {
        let encode = |key, mode| key_sequence(&Keystroke::parse(key).unwrap(), mode);
        assert_eq!(encode("ctrl-c", TermMode::empty()).as_deref(), Some("\x03"));
        assert_eq!(
            encode("up", TermMode::APP_CURSOR).as_deref(),
            Some("\x1bOA")
        );
        assert_eq!(
            encode("ctrl-left", TermMode::empty()).as_deref(),
            Some("\x1b[1;5D")
        );
        assert_eq!(encode("a", TermMode::empty()), None);
    }

    #[test]
    fn buffered_paste_uses_the_shell_mode_at_delivery() {
        let paste = || TerminalInput::Paste("first\nsecond\x1b".into());
        assert_eq!(paste().into_bytes(TermMode::empty()), b"first\rsecond");
        assert_eq!(
            paste().into_bytes(TermMode::BRACKETED_PASTE),
            b"\x1b[200~first\nsecond\x1b[201~"
        );
    }

    #[test]
    fn native_shell_runs_commands_and_reports_its_working_directory() {
        use std::time::{Duration, Instant};

        let cwd = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let target = cwd.join("src");
        let size = GridSize(WindowSize {
            num_lines: 24,
            num_cols: 100,
            cell_width: 8,
            cell_height: 18,
        });
        let (repaint, _output) = async_channel::bounded(1);
        let events = EventProxy(Arc::new(TerminalEvents {
            repaint,
            sender: Mutex::new(None),
            dimensions: Mutex::new(size.0),
            // Only a prompt emitted by the shell should signal readiness.
            cwd: Mutex::new(PathBuf::new()),
            exited: AtomicBool::new(false),
        }));
        let term = Arc::new(FairMutex::new(Term::new(
            Config::default(),
            &size,
            events.clone(),
        )));
        let session = ShellSession::start(term.clone(), events.clone(), cwd, size).unwrap();
        let send = |text: &'static [u8]| {
            session
                .events
                .0
                .sender
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .send(Msg::Input(text.into()))
                .unwrap();
        };
        let screen = || {
            let term = term.lock();
            term.bounds_to_string(
                CellPoint::new(Line(0), Column(0)),
                CellPoint::new(Line(23), Column(99)),
            )
        };
        #[cfg(windows)]
        {
            // ConPTY can discard input sent while PowerShell is initializing.
            // Wait for our first prompt's working-directory report before typing.
            let startup = Instant::now() + Duration::from_secs(60);
            while events.0.cwd.lock().unwrap().as_os_str().is_empty() {
                assert!(
                    !events.0.exited.load(Ordering::Relaxed) && Instant::now() < startup,
                    "PowerShell never reported its initial working directory:\n{}",
                    screen()
                );
                std::thread::sleep(Duration::from_millis(25));
            }
            send(b"Set-Location -LiteralPath src; Write-Output ('mdpeek_' + 'pty_ok')\r");
        }
        #[cfg(unix)]
        send(b"cd src && printf 'mdpeek_%s\\n' pty_ok\r");
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            #[cfg(windows)]
            let current = Some(events.0.cwd.lock().unwrap().clone());
            #[cfg(unix)]
            let current = shell_cwd(session.pty_fd, session.pid);
            if current.as_ref() == Some(&target) && screen().contains("mdpeek_pty_ok") {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "shell did not produce output in the requested directory: {current:?}\n{}",
                screen()
            );
            std::thread::sleep(Duration::from_millis(25));
        }
        send(b"exit\r");
        let deadline = Instant::now() + Duration::from_secs(20);
        while !events.0.exited.load(Ordering::Relaxed) {
            assert!(Instant::now() < deadline, "shell did not exit");
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

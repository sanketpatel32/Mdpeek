mod shell;
pub(crate) mod web;

use std::{
    cell::RefCell,
    ops::Range,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use ghostty_vt::{
    Event as VtEvent, RenderState, Terminal, TerminalOptions,
    render::{CellIterator, CursorVisualStyle, RowIterator},
    screen::{CellWide, TrackedGridRef},
    selection::{FormatOptions, Selection},
    style::{RgbColor, Style, Underline},
    terminal::{ClipboardWritePolicy, Mode, Point as VtPoint, PointCoordinate, ScrollViewport},
};
use gpui_kit::{
    component::{ActiveTheme as _, h_flex, v_flex},
    prelude::FluentBuilder as _,
    *,
};
use shell::ShellSession;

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
    input: mpsc::Sender<Vec<u8>>,
    cwd: Mutex<PathBuf>,
    exited: AtomicBool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct GridSize {
    rows: u16,
    cols: u16,
    cell_width: u16,
    cell_height: u16,
}

impl GridSize {
    fn fit(bounds: Bounds<Pixels>, cell_width: Pixels) -> Self {
        Self {
            rows: (bounds.size.height / LINE_HEIGHT).floor().clamp(1., 400.) as u16,
            cols: (bounds.size.width / cell_width).floor().clamp(2., 600.) as u16,
            cell_width: f32::from(cell_width).round() as u16,
            cell_height: f32::from(LINE_HEIGHT) as u16,
        }
    }
}

// Ghostty handles are thread-local. Only PTY bytes cross the UI thread boundary.
struct Engine {
    vt: Terminal,
    render: RefCell<RenderState>,
    events: Arc<TerminalEvents>,
}

impl Engine {
    fn new(
        size: GridSize,
        cwd: PathBuf,
    ) -> ghostty_vt::error::Result<(Self, mpsc::Receiver<Vec<u8>>)> {
        let mut vt = Terminal::new(TerminalOptions {
            cols: size.cols,
            rows: size.rows,
            ..Default::default()
        })?;
        vt.set_clipboard_write_policy(ClipboardWritePolicy::Deny);
        let color = |value: u32| {
            let [_, r, g, b] = value.to_be_bytes();
            RgbColor { r, g, b }
        };
        let mut palette = vt.default_color_palette()?;
        palette.0[..16].copy_from_slice(&ANSI.map(color));
        vt.set_default_color_palette(Some(palette))?;
        vt.set_default_fg_color(Some(color(FOREGROUND)))?;
        vt.set_default_bg_color(Some(color(BACKGROUND)))?;
        let (input, rx) = mpsc::channel();
        let mut engine = Self {
            vt,
            render: RefCell::new(RenderState::new()?),
            events: Arc::new(TerminalEvents {
                input,
                cwd: Mutex::new(cwd),
                exited: AtomicBool::new(false),
            }),
        };
        engine.resize(size)?;
        Ok((engine, rx))
    }

    fn resize(&mut self, size: GridSize) -> ghostty_vt::error::Result<()> {
        self.vt.resize(
            size.cols,
            size.rows,
            size.cell_width.into(),
            size.cell_height.into(),
        )
    }

    fn write(&mut self, bytes: &[u8]) {
        self.vt.vt_write(bytes);
        for event in self.vt.events() {
            match event {
                VtEvent::PtyWrite(reply) => {
                    let _ = self.events.input.send(reply);
                }
                VtEvent::TitleChanged(title) => {
                    if let Some(path) = title.strip_prefix(CWD_PREFIX).map(PathBuf::from)
                        && local_cwd(&path)
                    {
                        *self.events.cwd.lock().unwrap() = path;
                    }
                }
                _ => {}
            }
        }
    }

    fn selected_text(&self) -> Option<String> {
        let text = self
            .vt
            .format_selection_alloc(FormatOptions::new().with_unwrap(true).with_trim(true))
            .ok()??;
        Some(String::from_utf8_lossy(&text).into_owned())
    }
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

    fn into_bytes(self, bracketed: bool) -> Vec<u8> {
        match self {
            Self::Keys(text) => text.into_bytes(),
            Self::Paste(text) => {
                let text = text.replace(['\x1b', '\x03', '\0'], "");
                if bracketed {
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
    terminal: Option<Engine>,
    state: TerminalState,
    layout: Option<(Bounds<Pixels>, Pixels)>,
    grid_size: Option<GridSize>,
    pending_input: Vec<TerminalInput>,
    anchor: Option<TrackedGridRef>,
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
            pending_input: Vec::new(),
            anchor: None,
            marked: String::new(),
        }
    }

    pub fn cwd(&self) -> PathBuf {
        let Some(engine) = &self.terminal else {
            return self.initial_cwd.clone();
        };
        #[cfg(unix)]
        if let TerminalState::Running(session) = &self.state
            && !engine.events.exited.load(Ordering::Acquire)
            && let Some(path) = session.cwd()
        {
            *engine.events.cwd.lock().unwrap() = path.clone();
            return path;
        }
        engine.events.cwd.lock().unwrap().clone()
    }

    fn set_layout(&mut self, bounds: Bounds<Pixels>, cell_width: Pixels, cx: &mut Context<Self>) {
        self.layout = Some((bounds, cell_width));
        let size = GridSize::fit(bounds, cell_width);
        if self.grid_size == Some(size) {
            return;
        }
        if let Some(engine) = &mut self.terminal
            && let Err(error) = engine.resize(size)
        {
            self.state = TerminalState::Failed(error.to_string());
            cx.notify();
            return;
        }
        self.grid_size = Some(size);
        match &self.state {
            TerminalState::Running(session) => session.resize(size),
            TerminalState::Idle => self.start(size, cx),
            _ => {}
        }
        cx.notify();
    }

    fn start(&mut self, size: GridSize, cx: &mut Context<Self>) {
        let cwd = self.cwd();
        let (engine, input) = match Engine::new(size, cwd.clone()) {
            Ok(pair) => pair,
            Err(error) => {
                self.state = TerminalState::Failed(error.to_string());
                return;
            }
        };
        let events = engine.events.clone();
        self.terminal = Some(engine);
        self.state = TerminalState::Starting;
        let (output, rx) = async_channel::bounded::<Vec<u8>>(16);
        // Drain output even during startup so ConPTY can query the cursor.
        cx.spawn(async move |this, cx| {
            loop {
                let bytes = rx.recv().await;
                let closed = bytes.is_err();
                if this
                    .update(cx, |this, cx| {
                        if let Ok(bytes) = bytes
                            && let Some(engine) = &mut this.terminal
                        {
                            engine.write(&bytes);
                            for _ in 0..3 {
                                let Ok(bytes) = rx.try_recv() else { break };
                                engine.write(&bytes);
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                    || closed
                {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(1))
                    .await;
            }
        })
        .detach();
        let start = cx
            .background_executor()
            .spawn(async move { ShellSession::start(output, events, input, cwd, size) });
        cx.spawn(async move |this, cx| {
            let session = start.await;
            let _ = this.update(cx, |this, cx| {
                this.state = match session {
                    Ok(session) => {
                        if let Some(current) = this.grid_size
                            && current != size
                        {
                            session.resize(current);
                        }
                        TerminalState::Running(session)
                    }
                    Err(error) => TerminalState::Failed(error.to_string()),
                };
                for input in std::mem::take(&mut this.pending_input) {
                    this.send(input, cx);
                }
                cx.notify();
            });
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
            TerminalState::Running(_) => {}
        }
        if let Some(engine) = &mut self.terminal
            && !engine.events.exited.load(Ordering::Acquire)
        {
            let bytes = input.into_bytes(engine.vt.mode(Mode::BRACKETED_PASTE).unwrap_or(false));
            let _ = engine.events.input.send(bytes);
            self.anchor = None;
            let _ = engine.vt.set_selection(None);
            engine.vt.scroll_viewport(ScrollViewport::Bottom);
            cx.notify();
        }
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        if (modifiers.control && modifiers.shift) || modifiers.platform {
            if key.key == "c" {
                let selected = self.terminal.as_ref().and_then(Engine::selected_text);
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
        let application_cursor = self
            .terminal
            .as_ref()
            .is_some_and(|engine| engine.vt.mode(Mode::DECCKM).unwrap_or(false));
        if let Some(sequence) = key_sequence(key, application_cursor) {
            self.send(TerminalInput::Keys(sequence), cx);
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    fn select(&mut self, position: Point<Pixels>, start: bool, cx: &mut Context<Self>) {
        let (Some((bounds, width)), Some(terminal)) = (self.layout, &self.terminal) else {
            return;
        };
        let Some(size) = self.grid_size else { return };
        let vt = &terminal.vt;
        let x = ((position.x - bounds.origin.x) / width)
            .floor()
            .clamp(0., f32::from(size.cols - 1)) as u16;
        let y = ((position.y - bounds.origin.y) / LINE_HEIGHT)
            .floor()
            .clamp(0., f32::from(size.rows - 1)) as u32;
        let point = VtPoint::Viewport(PointCoordinate { x, y });
        if start {
            self.anchor = vt.track_grid_ref(point).ok();
            let _ = vt.set_selection(None);
        } else if let Some(anchor) = &self.anchor
            && let Ok(Some(first)) = anchor.snapshot(vt)
            && let Ok(last) = vt.grid_ref(point)
        {
            let _ = vt.set_selection(Some(&Selection::new(first, last, false)));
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
            TerminalState::Running(_)
                if self
                    .terminal
                    .as_ref()
                    .is_some_and(|engine| engine.events.exited.load(Ordering::Acquire)) =>
            {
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
                if this.anchor.is_some() && event.pressed_button == Some(MouseButton::Left) {
                    this.select(event.position, false, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.anchor = None;
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if let Some(terminal) = &mut this.terminal {
                    let lines = event.delta.pixel_delta(LINE_HEIGHT).y / LINE_HEIGHT;
                    if lines == 0. {
                        return;
                    }
                    let lines = if lines.abs() < 1. {
                        lines.signum() as i32
                    } else {
                        lines as i32
                    };
                    terminal
                        .vt
                        .scroll_viewport(ScrollViewport::Delta(-(lines as isize)));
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
                        let focus = pane.update(cx, |view, cx| {
                            let focus = view.focus.clone();
                            if let Some(terminal) = &view.terminal {
                                let _ = paint_grid(
                                    terminal,
                                    bounds,
                                    cell_width,
                                    &text_font,
                                    focus.is_focused(window),
                                    window,
                                    cx,
                                );
                            }
                            focus
                        });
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
        let vt = &self.terminal.as_ref()?.vt;
        let origin = bounds.origin
            + point(
                width * f32::from(vt.cursor_x().ok()?),
                LINE_HEIGHT * f32::from(vt.cursor_y().ok()?),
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

fn key_sequence(key: &Keystroke, application_cursor: bool) -> Option<String> {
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
        } else if application_cursor {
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

fn paint_grid(
    terminal: &Engine,
    bounds: Bounds<Pixels>,
    width: Pixels,
    font: &Font,
    focused: bool,
    window: &mut Window,
    cx: &mut App,
) -> ghostty_vt::error::Result<()> {
    let mut render = terminal.render.borrow_mut();
    let content = render.update(&terminal.vt)?;
    let cursor = content.cursor()?;
    let colors = content.colors()?;
    let color = |c: RgbColor| u32::from_be_bytes([0, c.r, c.g, c.b]);
    let text_style = |flags: Style, color: u32, len| {
        let mut font = font.clone();
        if flags.bold {
            font.weight = FontWeight::BOLD;
        }
        if flags.italic {
            font.style = FontStyle::Italic;
        }
        TextRun {
            len,
            font,
            color: rgb(color).into(),
            background_color: None,
            underline: (flags.underline != Underline::None).then_some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            }),
            strikethrough: None,
        }
    };
    let mut text = String::new();
    let mut run_position = None;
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
    let mut rows = RowIterator::new()?;
    let mut cells = CellIterator::new()?;
    let mut rows = rows.update(&content)?;
    let mut glyph = String::new();
    let cols = content.cols()?;
    while let Some(line) = rows.next() {
        let row = line.viewport_y()?;
        let mut cells = cells.update(line)?;
        for col in 0..cols {
            let Some(cell) = cells.next() else { break };
            let origin = bounds.origin + point(width * f32::from(col), LINE_HEIGHT * row as f32);
            let flags = cell.style()?;
            let mut fg = color(cell.fg_color()?.unwrap_or(colors.foreground));
            let mut bg = color(cell.bg_color()?.unwrap_or(colors.background));
            if flags.inverse {
                std::mem::swap(&mut fg, &mut bg);
            }
            if cell.is_selected()? {
                bg = 0x345477;
                fg = 0xffffff;
            }
            let is_cursor = focused
                && cursor.visible
                && cursor
                    .viewport
                    .is_some_and(|p| p.x == col && i32::from(p.y) == row);
            if is_cursor && cursor.visual_style == CursorVisualStyle::Block {
                bg = FOREGROUND;
                fg = BACKGROUND;
            }
            if bg != BACKGROUND {
                window.paint_quad(fill(Bounds::new(origin, size(width, LINE_HEIGHT)), rgb(bg)));
            }
            if is_cursor {
                let cursor_bounds = match cursor.visual_style {
                    CursorVisualStyle::Bar => Some(Bounds::new(origin, size(px(1.5), LINE_HEIGHT))),
                    CursorVisualStyle::Underline => Some(Bounds::new(
                        origin + point(px(0.), LINE_HEIGHT - px(2.)),
                        size(width, px(2.)),
                    )),
                    _ => None,
                };
                if let Some(cursor_bounds) = cursor_bounds {
                    window.paint_quad(fill(cursor_bounds, rgb(FOREGROUND)));
                }
            }
            let wide = cell.raw_cell()?.wide()?;
            let drawable =
                !flags.invisible && !matches!(wide, CellWide::SpacerTail | CellWide::SpacerHead);
            glyph.clear();
            if drawable {
                cell.graphemes_utf8(&mut glyph)?;
            }
            if glyph.is_empty() {
                glyph.push(' ');
            }
            let standalone = glyph.len() != 1 || wide == CellWide::Wide;
            if let Some((origin, previous_row, run_flags)) = run_position
                && (!drawable
                    || standalone
                    || previous_row != row
                    || run_end != col
                    || run_flags != flags
                    || run_color != fg)
            {
                paint_text(&mut text, origin, run_flags, run_color, window, cx);
                run_position = None;
            }
            if !drawable
                || (run_position.is_none() && glyph == " " && flags.underline == Underline::None)
            {
                continue;
            }
            text.push_str(&glyph);
            if standalone {
                // Wide glyphs and font fallback must not shift the next cell.
                paint_text(&mut text, origin, flags, fg, window, cx);
            } else {
                run_position.get_or_insert((origin, row, flags));
                run_color = fg;
                run_end = col + 1;
            }
        }
    }
    if let Some((origin, _, run_flags)) = run_position {
        paint_text(&mut text, origin, run_flags, run_color, window, cx);
    }
    content.clean()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        CellIterator, Engine, GridSize, Keystroke, Mode, Ordering, PathBuf, PointCoordinate,
        RowIterator, ScrollViewport, Selection, ShellSession, TerminalInput, VtPoint, key_sequence,
    };
    use ghostty_vt::fmt::{Formatter, FormatterOptions};

    const SIZE: GridSize = GridSize {
        rows: 24,
        cols: 100,
        cell_width: 8,
        cell_height: 18,
    };

    fn screen(engine: &Engine) -> String {
        let bytes = Formatter::new(&engine.vt, FormatterOptions::new().with_trim(true))
            .unwrap()
            .format_alloc()
            .unwrap();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn ghostty_handles_split_utf8_queries_modes_and_selection() {
        let (mut engine, input) = Engine::new(SIZE, PathBuf::new()).unwrap();
        engine.write(b"abc\x1b[6n\x1b[?1h\x1b[?2004h\xe7");
        engine.write(b"\x95\x8c");
        assert_eq!(input.try_recv().unwrap(), b"\x1b[1;4R");
        assert!(engine.vt.mode(Mode::DECCKM).unwrap());
        assert!(engine.vt.mode(Mode::BRACKETED_PASTE).unwrap());
        assert!(screen(&engine).contains("abc界"));
        let cell = |x| {
            engine
                .vt
                .grid_ref(VtPoint::Viewport(PointCoordinate { x, y: 0 }))
                .unwrap()
        };
        engine
            .vt
            .set_selection(Some(&Selection::new(cell(0), cell(2), false)))
            .unwrap();
        assert_eq!(engine.selected_text().as_deref(), Some("abc"));
        engine.resize(GridSize { cols: 60, ..SIZE }).unwrap();
        assert_eq!(engine.vt.cols().unwrap(), 60);
    }

    #[test]
    fn ghostty_render_snapshot_tracks_styles_and_scrollback() {
        let (mut engine, _) = Engine::new(GridSize { rows: 2, ..SIZE }, PathBuf::new()).unwrap();
        engine.write(b"\x1b[1;31mA\x1b[0m\r\nB\r\nC");
        assert_eq!(engine.vt.scrollback_rows().unwrap(), 1);
        engine.vt.scroll_viewport(ScrollViewport::Delta(-1));
        let mut render = engine.render.borrow_mut();
        let snapshot = render.update(&engine.vt).unwrap();
        let mut rows = RowIterator::new().unwrap();
        let mut rows = rows.update(&snapshot).unwrap();
        let row = rows.next().unwrap();
        assert_eq!(row.viewport_y().unwrap(), 0);
        let mut cells = CellIterator::new().unwrap();
        let mut cells = cells.update(row).unwrap();
        let cell = cells.next().unwrap();
        let mut glyph = String::new();
        cell.graphemes_utf8(&mut glyph).unwrap();
        assert_eq!(glyph, "A");
        assert!(cell.style().unwrap().bold);
        assert_eq!(
            cell.fg_color().unwrap(),
            Some(snapshot.colors().unwrap().palette[1])
        );
    }

    #[test]
    fn shell_keys_keep_control_and_application_cursor_modes() {
        let encode = |key, mode| key_sequence(&Keystroke::parse(key).unwrap(), mode);
        assert_eq!(encode("ctrl-c", false).as_deref(), Some("\x03"));
        assert_eq!(encode("up", true).as_deref(), Some("\x1bOA"));
        assert_eq!(encode("ctrl-left", false).as_deref(), Some("\x1b[1;5D"));
        assert_eq!(encode("a", false), None);
    }

    #[test]
    fn buffered_paste_uses_the_shell_mode_at_delivery() {
        let paste = || TerminalInput::Paste("first\nsecond\x1b".into());
        assert_eq!(paste().into_bytes(false), b"first\rsecond");
        assert_eq!(paste().into_bytes(true), b"\x1b[200~first\nsecond\x1b[201~");
    }

    #[test]
    fn native_shell_runs_commands_and_reports_its_working_directory() {
        use std::time::{Duration, Instant};

        let cwd = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let target = cwd.join("src");
        let (mut engine, input) = Engine::new(SIZE, PathBuf::new()).unwrap();
        let events = engine.events.clone();
        let (output, rx) = async_channel::bounded::<Vec<u8>>(16);
        let session = ShellSession::start(output, events.clone(), input, cwd, SIZE).unwrap();
        let send = |text: &[u8]| events.input.send(text.to_vec()).unwrap();
        let drain = |engine: &mut Engine| {
            while let Ok(bytes) = rx.try_recv() {
                engine.write(&bytes);
            }
        };
        session.resize(SIZE);
        #[cfg(windows)]
        {
            // ConPTY can discard input sent while PowerShell is initializing.
            // Wait for our first prompt's working-directory report before typing.
            let startup = Instant::now() + Duration::from_secs(60);
            while events.cwd.lock().unwrap().as_os_str().is_empty() {
                drain(&mut engine);
                assert!(
                    !events.exited.load(Ordering::Relaxed) && Instant::now() < startup,
                    "PowerShell never reported its initial working directory:\n{}",
                    screen(&engine)
                );
                std::thread::sleep(Duration::from_millis(25));
            }
            send(b"Set-Location -LiteralPath src; Write-Output ('mdpeek_' + 'pty_ok')\r");
        }
        #[cfg(unix)]
        send(b"cd src && printf 'mdpeek_%s\\n' pty_ok\r");
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            drain(&mut engine);
            #[cfg(windows)]
            let current = Some(events.cwd.lock().unwrap().clone());
            #[cfg(unix)]
            let current = session.cwd();
            if current.as_ref() == Some(&target) && screen(&engine).contains("mdpeek_pty_ok") {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "shell did not produce output in the requested directory: {current:?}\n{}",
                screen(&engine)
            );
            std::thread::sleep(Duration::from_millis(25));
        }
        let dir = tempfile::tempdir().unwrap();
        let detached = crate::detach::Detached::start(dir.path()).unwrap();
        assert!(crate::detach::resume(dir.path()));
        assert!(detached.requested());
        drop(detached);
        assert!(!events.exited.load(Ordering::Relaxed));
        assert!(screen(&engine).contains("mdpeek_pty_ok"));
        send(b"exit\r");
        let deadline = Instant::now() + Duration::from_secs(20);
        while !events.exited.load(Ordering::Relaxed) {
            drain(&mut engine);
            assert!(Instant::now() < deadline, "shell did not exit");
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

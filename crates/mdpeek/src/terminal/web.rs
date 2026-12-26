use super::*;
use anyhow::Result;
use serde_json::{Value, json};

pub(crate) struct WebTerminal {
    engine: Engine,
    session: ShellSession,
    output: async_channel::Receiver<Vec<u8>>,
    dirty: bool,
    exited: bool,
    size: GridSize,
}

fn dimensions(v: &Value) -> GridSize {
    GridSize {
        cols: v["cols"].as_u64().unwrap_or(80).clamp(2, 600) as u16,
        rows: v["rows"].as_u64().unwrap_or(24).clamp(1, 400) as u16,
        cell_width: 8,
        cell_height: 18,
    }
}

impl WebTerminal {
    pub fn start(cwd: PathBuf, args: &Value) -> Result<Self> {
        let size = dimensions(args);
        let (engine, input) = Engine::new(size, cwd.clone())?;
        let (tx, output) = async_channel::bounded(16);
        let session = ShellSession::start_with_profile(
            tx,
            engine.events.clone(),
            input,
            cwd,
            size,
            args["clean"] == true,
        )?;
        Ok(Self {
            engine,
            session,
            output,
            dirty: true,
            exited: false,
            size,
        })
    }

    pub fn command(&mut self, args: &Value) -> Result<Value> {
        let vt = &mut self.engine.vt;
        let text = || args["text"].as_str().unwrap_or_default().to_owned();
        let pos = |v: &Value| {
            VtPoint::Viewport(PointCoordinate {
                x: v[0]
                    .as_u64()
                    .unwrap_or_default()
                    .min(u64::from(self.size.cols - 1)) as u16,
                y: v[1]
                    .as_u64()
                    .unwrap_or_default()
                    .min(u64::from(self.size.rows - 1)) as u32,
            })
        };
        self.dirty = true;
        match args["op"].as_str().unwrap_or_default() {
            "resize" => {
                let size = dimensions(args);
                if size != self.size {
                    self.engine.resize(size)?;
                    self.session.resize(size);
                    self.size = size;
                }
            }
            "scroll" => vt.scroll_viewport(ScrollViewport::Delta(
                args["lines"].as_i64().unwrap_or(0).clamp(-400, 400) as isize,
            )),
            "select" => {
                vt.set_selection(Some(&Selection::new(
                    vt.grid_ref(pos(&args["a"]))?,
                    vt.grid_ref(pos(&args["b"]))?,
                    false,
                )))?;
            }
            "copy" => return Ok(json!(self.engine.selected_text())),
            "output" => {
                use ghostty_vt::fmt::{Formatter, FormatterOptions};
                let bytes =
                    Formatter::new(vt, FormatterOptions::new().with_trim(true))?.format_alloc()?;
                let start = bytes.len().saturating_sub(2 * 1024 * 1024);
                return Ok(json!(String::from_utf8_lossy(&bytes[start..])));
            }
            "keys" | "paste" => {
                let input = if args["op"] == "paste" {
                    TerminalInput::Paste(text())
                } else {
                    let mut seq = text();
                    if args["cursor"] == true && vt.mode(Mode::DECCKM)? {
                        seq = seq.replacen("\x1b[", "\x1bO", 1);
                    }
                    TerminalInput::Keys(seq)
                };
                vt.set_selection(None)?;
                vt.scroll_viewport(ScrollViewport::Bottom);
                self.engine
                    .events
                    .input
                    .send(input.into_bytes(vt.mode(Mode::BRACKETED_PASTE)?))?;
            }
            _ => anyhow::bail!("Unknown terminal command"),
        }
        Ok(Value::Null)
    }

    pub fn running(&self) -> bool {
        !self.engine.events.exited.load(Ordering::Acquire)
    }

    pub fn frame(&mut self) -> Result<Option<Value>> {
        for _ in 0..8 {
            let Ok(bytes) = self.output.try_recv() else {
                break;
            };
            self.engine.write(&bytes);
            self.dirty = true;
        }
        let exited = !self.running();
        if !self.dirty && self.exited == exited {
            return Ok(None);
        }
        self.exited = exited;
        self.dirty = false;
        let mut render = self.engine.render.borrow_mut();
        let snapshot = render.update(&self.engine.vt)?;
        let colors = snapshot.colors()?;
        let pack = |c: RgbColor| u32::from_be_bytes([0, c.r, c.g, c.b]);
        let cursor = snapshot.cursor()?;
        let mut rows = RowIterator::new()?;
        let mut cells = CellIterator::new()?;
        let mut rows = rows.update(&snapshot)?;
        let mut spans = Vec::new();
        let mut glyph = String::new();
        while let Some(row) = rows.next() {
            let y = row.viewport_y()?;
            let mut cells = cells.update(row)?;
            let mut x = 0;
            while let Some(cell) = cells.next() {
                let style = cell.style()?;
                let mut fg = pack(cell.fg_color()?.unwrap_or(colors.foreground));
                let mut bg = pack(cell.bg_color()?.unwrap_or(colors.background));
                if style.inverse {
                    std::mem::swap(&mut fg, &mut bg);
                }
                if cell.is_selected()? {
                    fg = 0xffffff;
                    bg = 0x345477;
                }
                glyph.clear();
                if !style.invisible {
                    cell.graphemes_utf8(&mut glyph)?;
                }
                let flags = u8::from(style.bold)
                    | u8::from(style.italic) << 1
                    | u8::from(style.underline != Underline::None) << 2;
                if !glyph.is_empty() || bg != BACKGROUND || flags != 0 {
                    spans.push(json!([x, y, glyph, fg, bg, flags]));
                }
                x += 1;
            }
        }
        snapshot.clean()?;
        let caret = cursor
            .viewport
            .filter(|_| cursor.visible)
            .map(|p| (p.x, p.y, format!("{:?}", cursor.visual_style)));
        Ok(Some(
            json!({"cells":spans,"cursor":caret,"exited":exited,"cwd":*self.engine.events.cwd.lock().unwrap()}),
        ))
    }
}

//! Local Solid desktop shell. Only paths chosen by the user, loaded from the
//! session or enumerated by the workspace are accessible through the bridge.
use crate::{
    document::{self, DocumentKind},
    export, history,
    pdf::PdfDocument,
    settings,
    spreadsheet::{Sheet, Workbook},
    terminal::web::WebTerminal,
    text_file::{self, TextFormat},
    workspace,
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

const HOME: &str = "mdpeek://localhost/";
const HTML: &[u8] = include_bytes!("../../../ui/dist/index.html");

enum Message {
    Request(String),
    Background(Value, HashSet<PathBuf>),
    Update(u64, Result<Option<crate::updater::PreparedUpdate>>),
}

pub fn run() -> Result<()> {
    let dir = settings::config_dir();
    if std::env::args_os().len() == 1 && crate::detach::resume(&dir) {
        return Ok(());
    }
    let mut detached: Option<crate::detach::Detached> = None;
    let event_loop = EventLoopBuilder::<Message>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let updates = event_loop.create_proxy();
    let replies = event_loop.create_proxy();
    let (jobs, queue) =
        std::sync::mpsc::sync_channel::<(Value, Option<PathBuf>, Option<PathBuf>)>(16);
    std::thread::spawn(move || {
        crate::dictionaries::cleanup(&settings::config_dir().join("dictionaries"));
        crate::search_index::cleanup(&settings::config_dir().join("cache"));
        while let Ok((msg, root, path)) = queue.recv() {
            let mut worker = Desktop::default();
            worker.roots.extend(root.clone());
            worker.files.extend(path);
            let response = worker.response(&msg);
            let warm = root
                .filter(|_| msg["op"] == "files" && response.get("error").is_none())
                .map(|root| (root, worker.files.iter().cloned().collect::<Vec<_>>()));
            if replies
                .send_event(Message::Background(response, worker.files))
                .is_err()
            {
                break;
            }
            // Show the tree as soon as the names are known. Index on the worker.
            if let Some((root, files)) = warm {
                crate::search_index::candidates(&root, &files, "");
            }
        }
    });
    let icon = image::load_from_memory(include_bytes!("../../../app-icon.png"))
        .ok()
        .and_then(|img| {
            let icon = img.thumbnail(64, 64).to_rgba8();
            let (w, h) = icon.dimensions();
            tao::window::Icon::from_rgba(icon.into_raw(), w, h).ok()
        });
    let window = WindowBuilder::new()
        .with_decorations(!cfg!(windows))
        .with_min_inner_size(tao::dpi::LogicalSize::new(360., 300.))
        .with_window_icon(icon)
        .with_title("MDpeek")
        .with_inner_size(tao::dpi::LogicalSize::new(1200., 800.))
        .build(&event_loop)?;
    let mut context = WebContext::new(Some(settings::config_dir().join("webview")));
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("mdpeek".into(), |_, _| {
            wry::http::Response::builder()
                .header("Content-Type", "text/html; charset=utf-8")
                .body(std::borrow::Cow::Borrowed(HTML))
                .unwrap()
        })
        .with_navigation_handler(|url| matches!(url.as_str(), HOME | "https://mdpeek.localhost/"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(Message::Request(req.into_body()));
        })
        .with_initialization_script(if cfg!(windows) {
            "window.mdpeekWindows = true;"
        } else {
            "window.mdpeekWindows = false;"
        })
        .with_url(HOME);
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder
            .with_https_scheme(true)
            .with_browser_accelerator_keys(false)
    };
    #[cfg(not(target_os = "linux"))]
    let web = builder.build(&window)?;
    #[cfg(target_os = "linux")]
    let web = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().context("No GTK container")?)?
    };
    let mut app = Desktop::default();
    let mut tick = Instant::now();
    event_loop.run(move |event, _, flow| {
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !app.dirty && !app.shells.values().any(WebTerminal::running) {
                    *flow = ControlFlow::Exit;
                    return;
                }
                let _ = web.evaluate_script("window.requestClose()");
            }
            Event::UserEvent(Message::Update(id, result)) => {
                app.checking = false;
                let response = match result {
                    Ok(update) => {
                        app.update = update;
                        json!({"id":id,"data":app.update.as_ref().map(|item|&item.version)})
                    }
                    Err(err) => json!({"id":id,"error":err.to_string()}),
                };
                let _ = web.evaluate_script(&format!("window.reply({response})"));
            }
            Event::UserEvent(Message::Background(response, files)) => {
                app.files.extend(files);
                let _ = web.evaluate_script(&format!("window.reply({response})"));
            }
            Event::UserEvent(Message::Request(raw)) => {
                let Ok(msg) = serde_json::from_str::<Value>(&raw) else {
                    return;
                };
                let Some(id) = msg["id"].as_u64() else { return };
                if msg["op"] == "checkUpdate"
                    && !app.checking
                    && app.update.is_none()
                    && crate::updater::supported()
                {
                    let tx = updates.clone();
                    app.checking = true;
                    std::thread::spawn(move || {
                        let _ = tx.send_event(Message::Update(id, crate::updater::prepare()));
                    });
                    return;
                }
                if msg["op"] == "assist" {
                    let tx = updates.clone();
                    std::thread::spawn(move || {
                        let response = match crate::assistant::complete(&msg) {
                            Ok(text) => json!({"id":id,"data":text}),
                            Err(err) => json!({"id":id,"error":err.to_string()}),
                        };
                        let _ = tx.send_event(Message::Background(response, HashSet::new()));
                    });
                    return;
                }
                if msg["op"] == "detach" {
                    let response = if detached.is_some() {
                        json!({"id":id,"data":true})
                    } else if !app.shells.values().any(WebTerminal::running) {
                        json!({"id":id,"data":false})
                    } else if let Ok(owner) = crate::detach::Detached::start(&dir) {
                        detached = Some(owner);
                        window.set_visible(false);
                        json!({"id":id,"data":true})
                    } else {
                        json!({"id":id,"error":"Could not keep this window running. Resume any hidden MDpeek window or use Quit MDpeek to end these terminals."})
                    };
                    let _ = web.evaluate_script(&format!("window.reply({response})"));
                    return;
                }
                if msg["op"] == "window" {
                    use tao::window::ResizeDirection::*;
                    match msg["action"].as_str().unwrap_or("") {
                        "minimize" => window.set_minimized(true),
                        "maximize" => window.set_maximized(!window.is_maximized()),
                        "drag" => {
                            let _ = window.drag_window();
                        }
                        edge if !window.is_maximized() => {
                            let direction = match edge {
                                "n" => North,
                                "e" => East,
                                "s" => South,
                                "w" => West,
                                "ne" => NorthEast,
                                "nw" => NorthWest,
                                "se" => SouthEast,
                                "sw" => SouthWest,
                                _ => return,
                            };
                            let _ = window.drag_resize_window(direction);
                        }
                        _ => {}
                    }
                    return;
                }
                if msg["op"] == "quit" {
                    *flow = ControlFlow::Exit;
                    return;
                }
                if msg["op"] == "title" {
                    let title = msg["title"].as_str().unwrap_or("MDpeek");
                    window.set_title(title);
                    app.dirty = msg["dirty"] == true;
                }
                let response = if matches!(
                    msg["op"].as_str(),
                    Some(
                        "files"
                            | "dictionary"
                            | "search"
                            | "inbox"
                            | "backlinks"
                            | "gitDiff"
                            | "peek"
                            | "pdfText"
                            | "pdfThumb"
                            | "drawingThumb"
                    )
                ) {
                    let root = msg["root"]
                        .as_str()
                        .map(PathBuf::from)
                        .filter(|dir| app.roots.contains(dir));
                    let path = msg["path"]
                        .as_str()
                        .map(PathBuf::from)
                        .filter(|file| app.files.contains(file));
                    if jobs.try_send((msg, root, path)).is_ok() {
                        return;
                    }
                    json!({"id":id,"error":"Workspace busy. Please retry."})
                } else {
                    app.response(&msg)
                };
                let _ = web.evaluate_script(&format!("window.reply({response})"));
            }
            Event::MainEventsCleared if !app.shells.is_empty() && Instant::now() >= tick => {
                if detached.as_ref().is_some_and(crate::detach::Detached::requested) {
                    detached = None;
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                }
                for (id, shell) in &mut app.shells {
                    if let Ok(Some(frame)) = shell.frame() {
                        let _ = web.evaluate_script(&format!("window.frame({id},{frame})"));
                    }
                }
                let delay = if detached.is_some() { 100 } else { 16 };
                tick = Instant::now() + Duration::from_millis(delay);
            }
            _ => {}
        }
        *flow = if app.shells.is_empty() {
            ControlFlow::Wait
        } else {
            ControlFlow::WaitUntil(tick)
        };
    })
}

#[derive(Default)]
struct Desktop {
    files: HashSet<PathBuf>,
    roots: HashSet<PathBuf>,
    originals: HashMap<PathBuf, (String, TextFormat)>,
    shells: HashMap<u64, WebTerminal>,
    dirty: bool,
    checking: bool,
    update: Option<crate::updater::PreparedUpdate>,
    shell_dirs: HashSet<PathBuf>,
}

fn png(mut page: crate::pdf::PdfPage) -> Result<String> {
    use image::ImageEncoder;
    for pixel in page.bgra.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes).write_image(
        &page.bgra,
        page.width.into(),
        page.height.into(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}

impl Desktop {
    fn search_results(&mut self, hits: Vec<workspace::SearchMatch>) -> Value {
        Value::Array(
            hits.into_iter()
                .map(|hit| {
                    let result = json!({"path":hit.path,"line":hit.line,"text":hit.text});
                    self.files.insert(hit.path);
                    result
                })
                .collect(),
        )
    }

    fn read(&mut self, path: PathBuf, index: usize) -> Result<Value> {
        ensure!(self.files.contains(&path), "Choose the file first");
        let kind = DocumentKind::from_path(&path);
        let mut result = json!({"path":path,"name":path.file_name().unwrap_or_default().to_string_lossy(),"kind":format!("{kind:?}"),"index":index});
        match kind {
            DocumentKind::Pdf => {
                let pdf = PdfDocument::open(&path)?;
                ensure!(index < pdf.page_count(), "Invalid page");
                result["count"] = json!(pdf.page_count());
                result["image"] = json!(png(pdf.render_page(index, 1600)?)?);
            }
            DocumentKind::Excalidraw => {
                result["image"] = drawing_image(&path, false)?;
            }
            DocumentKind::Image => {
                result["image"] = json!(image_uri(&path)?);
            }
            DocumentKind::Xlsx => {
                let mut book = Workbook::open(&path)?;
                ensure!(index < book.names.len(), "Invalid sheet");
                let sheet = book.sheet(index)?;
                result["count"] = json!(book.names.len());
                result["sheet"] = json!(book.names[index]);
                result["rows"] = json!(sheet.web_rows());
                result["dimensions"] = json!(sheet.dimensions());
            }
            _ => {
                let (text, format) = text_file::read_text(&path)?;
                if kind == DocumentKind::Csv {
                    let sheet = Sheet::delimited(
                        &text,
                        if path
                            .extension()
                            .is_some_and(|s| s.eq_ignore_ascii_case("tsv"))
                        {
                            b'\t'
                        } else {
                            b','
                        },
                    )?;
                    result["rows"] = json!(sheet.web_rows());
                    result["dimensions"] = json!(sheet.dimensions());
                }
                result["text"] = json!(text);
                result["encoding"] =
                    json!(format!("{} · {}", format.label(), format.line_ending()));
                self.originals.insert(path, (text, format));
            }
        }
        Ok(result)
    }

    fn response(&mut self, m: &Value) -> Value {
        match self.request(m) {
            Ok(data) => json!({"id":m["id"],"data":data}),
            Err(err) => json!({"id":m["id"],"error":format!("{err:#}")}),
        }
    }

    fn request(&mut self, m: &Value) -> Result<Value> {
        let op = m["op"].as_str().context("Missing command")?;
        let path = PathBuf::from(m["path"].as_str().unwrap_or_default());
        let text = m["text"].as_str().unwrap_or_default();
        let index = m["index"].as_u64().unwrap_or(0) as usize;
        let root = m["root"].as_str().map(PathBuf::from);
        if let Some(dir) = &root {
            ensure!(self.roots.contains(dir), "Select a workspace first");
        }
        match op {
            "title" => {}
            "releaseBuffer" => {
                self.originals.remove(&path);
            }
            "checkUpdate" => {
                ensure!(!self.checking, "Already checking for updates");
                return Ok(json!(self.update.as_ref().map(|item| &item.version)));
            }
            "installUpdate" => {
                ensure!(!self.dirty, "Save changes before updating");
                self.update
                    .as_mut()
                    .context("No update available")?
                    .launch()?;
            }

            "mermaid" => {
                ensure!(text.len() < 32 * 1024, "Diagram too large");
                return Ok(crate::mermaid::diagram(text).unwrap_or_default());
            }
            "math" => return Ok(json!(crate::math::prettify_math_source(text))),
            "changed" => {
                ensure!(self.files.contains(&path), "Unknown file");
                let stamp = std::fs::metadata(&path)?
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_millis();
                return Ok(json!(stamp));
            }
            "backlinks" => {
                ensure!(self.files.contains(&path), "Unknown file");
                let hits = workspace::find_backlinks(
                    &root.context("No folder")?,
                    &path,
                    &HashMap::new(),
                    200,
                );
                return Ok(self.search_results(hits));
            }
            "snippet" => {
                crate::templates::save_template(m["name"].as_str().context("Enter a name")?, text)?;
            }

            "daily" => {
                let file = crate::workspace_tools::daily(
                    &root.context("Open a folder first")?,
                    m["date"].as_str(),
                    m["carry"] == true,
                )?;
                self.files.insert(file.clone());
                return self.read(file, 0);
            }
            "createChild" => {
                let folder = m["directory"] == true;
                let file = crate::workspace_tools::create(
                    &root.context("Open a folder first")?,
                    text,
                    folder,
                )?;
                if !folder {
                    self.files.insert(file.clone());
                    return self.read(file, 0);
                }
            }
            "inbox" => {
                let items = crate::workspace_tools::inbox(
                    &root.context("Open a folder first")?,
                    &m["buffers"],
                );
                self.files.extend(
                    items
                        .iter()
                        .filter_map(|item| item["path"].as_str().map(PathBuf::from)),
                );
                return Ok(Value::Array(items));
            }
            "gitDiff" => {
                ensure!(self.files.contains(&path), "Open the document first");
                return Ok(json!(crate::workspace_tools::git_diff(
                    &root.context("Open a folder first")?,
                    &path
                )?));
            }
            "drawingThumb" => {
                ensure!(
                    self.files.contains(&path)
                        && DocumentKind::from_path(&path) == DocumentKind::Excalidraw,
                    "Select a drawing"
                );
                return drawing_image(&path, true);
            }
            "pdfText" | "pdfThumb" => {
                ensure!(
                    self.files.contains(&path)
                        && DocumentKind::from_path(&path) == DocumentKind::Pdf,
                    "Choose a PDF first"
                );
                if op == "pdfThumb" {
                    let doc = PdfDocument::open(&path)?;
                    ensure!(index < doc.page_count(), "Invalid page");
                    return Ok(json!(png(doc.render_page(index, 180)?)?));
                }
                let file = lopdf::Document::load(&path)?;
                let mut pages = Vec::new();
                let mut bytes = 0;
                for page in file.get_pages().into_keys() {
                    let content = file.extract_text(&[page]).unwrap_or_default();
                    bytes += content.len();
                    ensure!(bytes <= 16 * 1024 * 1024, "PDF text exceeds 16 MiB");
                    pages.push(content);
                }
                return Ok(json!(pages));
            }
            "peek" => {
                ensure!(
                    self.files.contains(&path) && DocumentKind::from_path(&path).is_text_editable(),
                    "Choose a text file"
                );
                let (text, _) = text_file::read_text(&path)?;
                return Ok(json!(text.chars().take(8000).collect::<String>()));
            }
            "fillTemplate" => {
                return Ok(json!(crate::templates::fill_placeholders(
                    text,
                    m["name"].as_str().unwrap_or_default(),
                    chrono::Local::now()
                )));
            }
            "drawing" => {
                if let Some(mut dest) = rfd::FileDialog::new()
                    .set_file_name("Drawing.excalidraw")
                    .save_file()
                {
                    if dest.extension().is_none() {
                        dest.set_extension("excalidraw");
                    }
                    crate::drawing::create(&dest)?;
                    self.files.insert(dest.clone());
                    return self.read(dest, 0);
                }
            }
            "mcp" => {
                ensure!(
                    self.files.contains(&path)
                        && DocumentKind::from_path(&path) == DocumentKind::Excalidraw,
                    "Unknown drawing"
                );
                return Ok(json!(crate::drawing_agent::config(&path)?));
            }
            "transform" => {
                use crate::text_transform::{TransformOperation::*, apply_transform};
                let offset = |field: &str| -> Result<usize> {
                    let n = m[field].as_u64().context("Missing offset")? as usize;
                    ensure!(text.is_char_boundary(n), "Invalid offset");
                    Ok(n)
                };
                let a = offset("a")?;
                let b = offset("b")?;
                ensure!(a <= b, "Invalid selection");
                let result = match m["action"].as_str().unwrap_or_default() {
                    "Duplicate lines" => crate::editor_ops::duplicate_lines(text, a, b),
                    "Join lines" => crate::editor_ops::join_line(text, a),
                    "Move lines up" => crate::editor_ops::move_lines(text, a, b, true),
                    "Move lines down" => crate::editor_ops::move_lines(text, a, b, false),
                    action => apply_transform(
                        text,
                        a,
                        b,
                        match action {
                            "Sort ascending" => SortAscending,
                            "Sort descending" => SortDescending,
                            "Uppercase" => Uppercase,
                            "Lowercase" => Lowercase,
                            "Title case" => TitleCase,
                            "Toggle case" => ToggleCase,
                            "Table of contents" => InsertToc,
                            "Insert date" => InsertDate,
                            _ => bail!("Unknown edit"),
                        },
                    ),
                };
                let start = result.text[..result.start].encode_utf16().count();
                let end = result.text[..result.end].encode_utf16().count();
                return Ok(json!({"text":result.text,"start":start,"end":end}));
            }
            "table" => {
                let mut table = crate::table::parse_table_at(text, index)
                    .context("Place the cursor in a Markdown table")?;
                if m["rows"].is_null() {
                    return Ok(json!(table.rows));
                }
                let rows: Vec<Vec<String>> = serde_json::from_value(m["rows"].clone())?;
                ensure!(
                    !rows.is_empty()
                        && !rows[0].is_empty()
                        && rows.iter().all(|row| row.len() == rows[0].len()),
                    "Invalid table"
                );
                table
                    .alignments
                    .resize(rows[0].len(), crate::table::Alignment::None);
                table.set_cells(rows);
                let mut output = text.to_owned();
                output.replace_range(table.start..table.end, &crate::table::emit_table(&table));
                return Ok(json!(output));
            }
            "init" => {
                let mut session = settings::load_session();
                let args = std::env::args_os()
                    .skip(1)
                    .filter_map(|p| std::path::absolute(p).ok())
                    .collect::<Vec<_>>();
                if let Some(dir) = args.iter().find(|p| p.is_dir()) {
                    session.space.root_dir = Some(dir.clone());
                    session.space.sidebar_visible = true;
                }
                for file in args.into_iter().filter(|p| p.is_file()) {
                    if !session.space.open_paths.contains(&file) {
                        session.space.open_paths.push(file.clone());
                    }
                    session.space.active = session
                        .space
                        .open_paths
                        .iter()
                        .position(|p| *p == file)
                        .unwrap_or(0);
                }
                for space in std::iter::once(&session.space).chain(&session.other_spaces) {
                    self.files.extend(space.open_paths.iter().cloned());
                    self.roots.extend(space.root_dir.clone());
                    self.shell_dirs
                        .extend(space.terminal.directories().cloned());
                }
                session.recent_folders.retain(|dir| dir.is_dir());
                self.roots.extend(session.recent_folders.iter().cloned());
                self.files.extend(
                    session
                        .recent_paths
                        .iter()
                        .chain(&session.pinned_paths)
                        .cloned(),
                );
                let templates=crate::templates::list_templates().into_iter().map(|t|json!({"name":t.name,"source":t.source,"custom":t.path.is_some(),"text":crate::templates::fill_placeholders(&t.source,&t.name,chrono::Local::now())})).collect::<Vec<_>>();
                return Ok(
                    json!({"session":session,"settings":settings::load_settings(),"templates":templates,"updates":crate::updater::supported()}),
                );
            }
            "session" => {
                let state: settings::SessionState = serde_json::from_value(m["state"].clone())?;
                for space in std::iter::once(&state.space).chain(&state.other_spaces) {
                    ensure!(
                        space.open_paths.iter().all(|p| self.files.contains(p))
                            && space
                                .root_dir
                                .as_ref()
                                .is_none_or(|dir| self.roots.contains(dir)),
                        "Unknown session path"
                    );
                }
                ensure!(
                    state
                        .recent_paths
                        .iter()
                        .chain(&state.pinned_paths)
                        .all(|p| self.files.contains(p)),
                    "Unknown file"
                );
                ensure!(
                    state
                        .recent_folders
                        .iter()
                        .all(|root| self.roots.contains(root)),
                    "Unknown recent folder"
                );
                settings::save_session(&state)?;
            }
            "settings" => settings::save_settings(&serde_json::from_value(m["settings"].clone())?)?,
            "folder" => {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    self.roots.insert(dir.clone());
                    return Ok(json!(dir));
                }
            }
            "files" => {
                let dir = root.context("No folder")?;
                let files = workspace::collect_files(&dir, 10000);
                self.files.extend(files.iter().cloned());
                return Ok(json!(files));
            }
            "dictionary" => return crate::dictionaries::load(text, m["remove"] == true),
            "search" => {
                let hits = workspace::search_files(&root.context("No folder")?, text, 200);
                return Ok(self.search_results(hits));
            }
            "open" => {
                if let Some(file) = rfd::FileDialog::new().pick_file() {
                    self.files.insert(file.clone());
                    return self.read(file, 0);
                }
            }
            "read" => return self.read(path, index),
            "relative" => {
                ensure!(self.files.contains(&path), "Unknown document");
                let parent = path.parent().context("Missing parent")?;
                let base = root
                    .as_deref()
                    .filter(|r| path.starts_with(r))
                    .unwrap_or(parent);
                ensure!(
                    Path::new(text).is_relative() && !text.contains(':'),
                    "Local links only"
                );
                let file = parent.join(text).canonicalize()?;
                ensure!(
                    file.starts_with(base.canonicalize()?) && file.is_file(),
                    "Link outside workspace"
                );
                if m["image"] == true {
                    return Ok(json!(image_uri(&file)?));
                }
                self.files.insert(file.clone());
                return self.read(file, 0);
            }
            "compare" => {
                ensure!(self.originals.contains_key(&path), "Unknown file");
                let (disk, _) = text_file::read_text(&path)?;
                let modified: chrono::DateTime<chrono::Local> =
                    std::fs::metadata(&path)?.modified()?.into();
                return Ok(
                    json!({"disk":disk,"modified":modified.format("%Y-%m-%d %H:%M:%S").to_string()}),
                );
            }
            "copyText" => {
                ensure!(
                    text.len() <= text_file::MAX_TEXT_BYTES as usize,
                    "File too large"
                );
                let bytes = text_file::convert(
                    text,
                    m["encoding"].as_str().unwrap_or_default(),
                    m["ending"].as_str().unwrap_or_default(),
                )?;
                if let Some(dest) = rfd::FileDialog::new()
                    .set_file_name(m["name"].as_str().unwrap_or("Copy.txt"))
                    .save_file()
                {
                    ensure!(
                        DocumentKind::from_path(&dest).is_text_editable(),
                        "Choose a text file"
                    );
                    ensure!(
                        !same_file::is_same_file(&path, &dest).unwrap_or(false),
                        "Choose another name for this copy"
                    );
                    workspace::write_file_atomically(&dest, bytes)?;
                    return Ok(json!(true));
                }
            }
            "save" => {
                let format = self.originals.get(&path).map(|p| p.1).unwrap_or_default();
                let dest = if m["as"] == true || path.as_os_str().is_empty() {
                    let Some(dest) = rfd::FileDialog::new()
                        .set_file_name(m["name"].as_str().unwrap_or("Untitled.md"))
                        .save_file()
                    else {
                        return Ok(Value::Null);
                    };
                    dest
                } else {
                    let original = self
                        .originals
                        .get(&path)
                        .context("Open the document before saving")?;
                    let disk = text_file::read_text(&path)?;
                    ensure!(
                        disk.1 == original.1
                            && disk.0
                                == m["reviewed"]
                                    .as_str()
                                    .or_else(|| m["expected"].as_str())
                                    .unwrap_or(&original.0),
                        "File changed on disk. Reload or use Save As."
                    );
                    path
                };
                ensure!(
                    DocumentKind::from_path(&dest).is_text_editable(),
                    "Choose a text file"
                );
                ensure!(
                    text.len() <= text_file::MAX_TEXT_BYTES as usize,
                    "File too large"
                );
                if dest.is_file()
                    && settings::load_settings().version_history
                    && DocumentKind::from_path(&dest) == DocumentKind::Markdown
                {
                    history::record_previous_version(&dest, text, false)?;
                }
                let bytes = format.encode(text);
                ensure!(
                    bytes.len() <= text_file::MAX_TEXT_BYTES as usize,
                    "Encoded document exceeds the 32 MiB editing limit"
                );
                workspace::write_file_atomically(&dest, bytes)?;
                self.files.insert(dest.clone());
                return self.read(dest, 0);
            }
            "history" => {
                ensure!(self.files.contains(&path), "Unknown file");
                let versions = history::list_versions(&path);
                if m["index"].is_number() {
                    return Ok(json!(history::read_version(
                        versions.get(index).context("Unknown version")?
                    )?));
                }
                return Ok(json!(
                    versions
                        .iter()
                        .map(history::version_label)
                        .collect::<Vec<_>>()
                ));
            }
            "json" => {
                document::validate_json(text)?;
                return Ok(json!(document::rewrite_json(text, m["compact"] == true)?));
            }
            "links" => {
                ensure!(self.files.contains(&path), "Save the document first");
                let broken = crate::links::broken_links(
                    text,
                    path.parent().context("No parent")?,
                    root.as_deref(),
                );
                return Ok(json!(
                    broken
                        .iter()
                        .map(|b| format!("Line {} · {}", b.line, b.target))
                        .collect::<Vec<_>>()
                ));
            }
            "annotate" => {
                ensure!(self.files.contains(&path), "Unknown PDF");
                if let Some(dest) = rfd::FileDialog::new()
                    .set_file_name("Annotated.pdf")
                    .save_file()
                {
                    let marks = serde_json::from_value(m["marks"].clone())?;
                    PdfDocument::open(&path)?.save_copy(&dest, &marks)?;
                    return Ok(json!(true));
                }
            }
            "exportPng" => {
                ensure!(
                    self.files.contains(&path)
                        && DocumentKind::from_path(&path) == DocumentKind::Excalidraw,
                    "Choose a drawing first"
                );
                ensure!(text.len() < 64 * 1024 * 1024, "Drawing too large");
                let bytes = STANDARD.decode(text)?;
                ensure!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "Expected PNG");
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("PNG", &["png"])
                    .set_file_name("Drawing.png")
                    .save_file()
                {
                    ensure!(
                        dest.extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("png")),
                        "Choose a PNG file"
                    );
                    workspace::write_file_atomically(&dest, bytes)?;
                    return Ok(json!(true));
                }
            }
            "export" => {
                let kind = m["format"].as_str().context("Choose format")?;
                let name = m["name"].as_str().unwrap_or("Document");
                let bytes = match kind {
                    "pdf" => export::markdown_to_pdf(name, text),
                    "html" => {
                        let theme = match m["theme"].as_str() {
                            Some("Book") => "body{font:18px/1.8 Georgia,serif}",
                            Some("Compact") => "body{font-size:13px;line-height:1.35}",
                            _ => "",
                        };
                        let mut theme = theme.to_owned();
                        if let Some(px) = m["fontSize"].as_u64().filter(|v| (10..=32).contains(v)) {
                            theme.push_str(&format!("body{{font-size:{px}px}}"));
                        }
                        if let Some(color) = m["headingColor"]
                            .as_str()
                            .and_then(|s| s.strip_prefix('#'))
                            .filter(|s| s.len() == 6 && s.bytes().all(|c| c.is_ascii_hexdigit()))
                        {
                            theme.push_str(&format!("h1,h2,h3,h4,h5,h6{{color:#{color}}}"));
                        }
                        let breaks = if m["pageBreaks"] == true {
                            "h1:not(:first-child){break-before:page}"
                        } else {
                            ""
                        };
                        export::markdown_to_html_document(name, text)
                            .replacen("</style>", &format!("{theme}{breaks}</style>"), 1)
                            .into_bytes()
                    }
                    "txt" => export::markdown_to_plain_text(text).into_bytes(),
                    _ => bail!("Invalid format"),
                };
                if let Some(dest) = rfd::FileDialog::new()
                    .set_file_name(format!("{name}.{kind}"))
                    .save_file()
                {
                    workspace::write_file_atomically(&dest, bytes)?;
                    return Ok(json!(true));
                }
            }
            "shell" => {
                let id = m["shell"].as_u64().context("Missing terminal")?;
                match m["action"].as_str() {
                    Some("open") => {
                        ensure!(self.shells.len() < 32, "Too many terminals");
                        let saved = m["cwd"]
                            .as_str()
                            .map(PathBuf::from)
                            .filter(|p| self.shell_dirs.contains(p) && p.is_dir());
                        let cwd = saved
                            .or(root)
                            .or_else(|| {
                                path.parent()
                                    .filter(|_| self.files.contains(&path))
                                    .map(Path::to_owned)
                            })
                            .or_else(std::env::home_dir)
                            .context("No working directory")?;
                        self.shells.insert(id, WebTerminal::start(cwd, m)?);
                    }
                    Some("close") => {
                        self.shells.remove(&id);
                    }
                    Some(action) => {
                        let mut args = m.clone();
                        args["op"] = json!(action);
                        return self
                            .shells
                            .get_mut(&id)
                            .context("Terminal is closed")?
                            .command(&args);
                    }
                    _ => bail!("Invalid terminal action"),
                }
            }
            _ => bail!("Unknown command"),
        }
        Ok(Value::Null)
    }
}

fn drawing_image(path: &Path, thumbnail: bool) -> Result<Value> {
    use excalidraw_render::{OutputFormat, RenderRequest, Renderer, SceneDocument, Sizing};
    let source = crate::drawing::read(path)?;
    if serde_json::from_slice::<Value>(&source)?["elements"]
        .as_array()
        .is_some_and(|items| items.iter().all(|e| e["isDeleted"] == true))
    {
        return Ok(json!(
            "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='1200' height='800'%3E%3C/svg%3E"
        ));
    }
    let scene = SceneDocument::parse(&source)?;
    let request = RenderRequest::builder(OutputFormat::Png)
        .sizing(Sizing::MaxDimension(if thumbnail { 300. } else { 1800. }))
        .padding(32.)
        .build()?;
    let output = Renderer::new().render(&scene, &request)?;
    Ok(json!(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(output.artifact().bytes())
    )))
}

fn image_uri(path: &Path) -> Result<String> {
    ensure!(
        DocumentKind::from_path(path) == DocumentKind::Image
            && path.metadata()?.len() <= 64 * 1024 * 1024,
        "Unsupported image or larger than 64 MiB"
    );
    let ext = path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let media = match ext.as_str() {
        "jpg" => "jpeg",
        "svg" => "svg+xml",
        other => other,
    };
    Ok(format!(
        "data:image/{media};base64,{}",
        STANDARD.encode(std::fs::read(path)?)
    ))
}

#[cfg(test)]
mod tests {
    use super::{Desktop, json};

    #[test]
    fn search_allows_opening_only_matching_files_in_selected_roots() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.md");
        let other = dir.path().join("other.md");
        std::fs::write(&path, "first\nneedle").unwrap();
        std::fs::write(&other, "unrelated").unwrap();
        let mut app = Desktop::default();
        let search = json!({"op":"search","root":dir.path(),"text":"needle"});
        assert!(app.request(&search).is_err());
        app.roots.insert(dir.path().to_owned());
        assert_eq!(
            app.request(&search).unwrap(),
            json!([{"path":path,"line":2,"text":"needle"}])
        );
        assert!(app.request(&json!({"op":"read","path":other})).is_err());
        assert_eq!(
            app.request(&json!({"op":"read","path":path})).unwrap()["text"],
            "first\nneedle"
        );
    }

    #[test]
    fn bridge_preserves_text_format_and_rejects_conflicts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("note.txt");
        std::fs::write(&path, b"\xef\xbb\xbfhello\r\n").unwrap();
        let mut app = Desktop::default();
        let read = json!({"op":"read","path":path});
        let save = json!({"op":"save","path":path,"text":"world\n"});
        assert!(app.request(&read).is_err());
        assert!(app.request(&save).is_err());
        app.files.insert(path.clone());
        assert_eq!(app.request(&read).unwrap()["text"], "hello\n");
        app.request(&save).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"\xef\xbb\xbfworld\r\n");
        std::fs::write(&path, "external edit").unwrap();
        assert!(app.request(&save).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "external edit");
        let review = app.request(&json!({"op":"compare","path":path})).unwrap();
        assert_eq!(review["disk"], "external edit");
        std::fs::write(&path, "second change").unwrap();
        assert!(
            app.request(&json!({"op":"save","path":path,"text":"draft","reviewed":review["disk"]}))
                .is_err()
        );
        assert_eq!(std::fs::read_to_string(path).unwrap(), "second change");
    }

    #[test]
    fn bridge_preserves_json_and_checks_utf8_boundaries() {
        let mut app = Desktop::default();
        let data = app
            .request(&json!({"op":"json","text":r#"{"a": 1, "a": 2}"#,"compact":true}))
            .unwrap();
        assert_eq!(data, r#"{"a":1,"a":2}"#);
        let mut edit = json!({"op":"transform","text":"界abc","action":"Uppercase","a":1,"b":6});
        assert!(app.request(&edit).is_err());
        edit["a"] = json!(3);
        let transformed = app.request(&edit).unwrap();
        assert_eq!(transformed["text"], "界ABC");
        assert_eq!(transformed["start"], 1);
    }
}

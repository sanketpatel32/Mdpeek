use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use excalidraw_render::SceneDocument;
use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::NamedTempFile;

pub const MAX_BYTES: u64 = 16 * 1024 * 1024;

fn check_path(path: &Path) -> Result<()> {
    ensure!(
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("excalidraw")),
        "Choose a file ending in .excalidraw"
    );
    Ok(())
}

pub fn read(path: &Path) -> Result<Vec<u8>> {
    check_path(path)?;
    let mut bytes = Vec::new();
    let file = File::open(path)?;
    ensure!(
        file.metadata()?.is_file(),
        "Expected a regular drawing file"
    );
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX_BYTES, "Drawing exceeds 16 MiB");
    Ok(bytes)
}

pub fn create(path: &Path) -> Result<()> {
    check_path(path)?;
    let scene = json!({
        "type":"excalidraw","version":2,"source":env!("CARGO_PKG_REPOSITORY"),
        "elements":[],"appState":{"viewBackgroundColor":"#ffffff"},"files":{}
    });
    let mut file = NamedTempFile::new_in(path.parent().context("Missing folder")?)?;
    serde_json::to_writer(&mut file, &scene)?;
    file.persist_noclobber(path)?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    #[serde(default)]
    elements: Vec<Value>,
    #[serde(default)]
    delete: Vec<String>,
}

fn number(value: &Value) -> Result<f64> {
    value
        .as_f64()
        .filter(|v| v.abs() <= 10_000_000.)
        .context("Missing or invalid coordinate")
}

fn update_element(element: &mut Value, patch: &Value) -> Result<()> {
    let new = element.is_null();
    let now = chrono::Utc::now().timestamp_millis();
    if new {
        *element = json!({
            "id":patch["id"], "type":patch["type"], "x":0, "y":0,
            "width":120, "height":80, "angle":0, "strokeColor":"#1e1e1e",
            "backgroundColor":"transparent","fillStyle":"solid","strokeWidth":2,
            "strokeStyle":"solid","roughness":1,"opacity":100,"groupIds":[],
            "frameId":null,"roundness":null,"seed":now & 0x7fffffff,
            "isDeleted":false,"boundElements":null,"link":null,"locked":false
        });
    }
    ensure!(element["locked"] != true, "Element is locked");
    for (key, value) in patch.as_object().context("Expected an element")? {
        match key.as_str() {
            "id" => continue,
            "type" => ensure!(element[key] == *value, "Cannot change element type"),
            "x" | "y" | "angle" => {
                number(value)?;
            }
            "width" | "height" => ensure!(number(value)? >= 0., "Invalid size"),
            "fontSize" | "strokeWidth" => {
                ensure!((0.1..=512.).contains(&number(value)?), "Invalid size")
            }
            "opacity" => ensure!((0.0..=100.).contains(&number(value)?), "Invalid opacity"),
            "roughness" => ensure!(matches!(value.as_u64(), Some(0..=2)), "Invalid roughness"),
            "strokeColor" | "backgroundColor" | "text" => {
                ensure!(value.is_string(), "Expected a string")
            }
            "points" => ensure!(
                matches!(
                    element["type"].as_str(),
                    Some("arrow" | "line" | "freedraw")
                ),
                "Points require a line, arrow or stroke"
            ),
            _ => anyhow::bail!("Unknown property {key}"),
        }
        element[key] = value.clone();
    }
    let kind = element["type"]
        .as_str()
        .context("New elements require a type")?;
    match kind {
        "rectangle" | "ellipse" | "diamond" => {}
        "text" => {
            if new {
                element["fontFamily"] = json!(5);
                element["lineHeight"] = json!(1.25);
                element["textAlign"] = json!("left");
                element["verticalAlign"] = json!("top");
                element["containerId"] = Value::Null;
                element["autoResize"] = json!(true);
                if patch.get("fontSize").is_none() {
                    element["fontSize"] = json!(20);
                }
            }
            if new || patch.get("text").is_some() || patch.get("fontSize").is_some() {
                let text = element["text"].as_str().context("Text is required")?;
                let size = number(&element["fontSize"])?;
                let cols = text
                    .split('\n')
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(1);
                let rows = text.split('\n').count();
                element["originalText"] = element["text"].clone();
                if patch.get("width").is_none() {
                    element["width"] = json!(size * 0.6 * cols as f64);
                }
                if patch.get("height").is_none() {
                    element["height"] = json!(size * 1.25 * rows as f64);
                }
            }
        }
        "arrow" | "line" | "freedraw" => {
            let arrow = kind == "arrow";
            let free = kind == "freedraw";
            if new && free {
                element["pressures"] = json!([]);
                element["simulatePressure"] = json!(true);
            } else if new {
                element["startBinding"] = Value::Null;
                element["endBinding"] = Value::Null;
                element["startArrowhead"] = Value::Null;
                element["endArrowhead"] = if arrow { json!("arrow") } else { Value::Null };
            }
            if new || patch.get("points").is_some() {
                let points = element["points"]
                    .as_array()
                    .context("Expected relative points")?;
                ensure!(points.len() >= 2, "Supply at least two points");
                let mut bounds = [[0f64; 2]; 2];
                for (index, point) in points.iter().enumerate() {
                    ensure!(
                        point.as_array().is_some_and(|p| p.len() == 2),
                        "Expected [x,y]"
                    );
                    for axis in 0..2 {
                        let n = number(&point[axis])?;
                        ensure!(index != 0 || n == 0., "Points must start at [0,0]");
                        bounds[axis][0] = bounds[axis][0].min(n);
                        bounds[axis][1] = bounds[axis][1].max(n);
                    }
                }
                element["width"] = json!(bounds[0][1] - bounds[0][0]);
                element["height"] = json!(bounds[1][1] - bounds[1][0]);
            }
        }
        _ => anyhow::bail!("Unsupported element type {kind}"),
    }
    element["isDeleted"] = json!(false);
    element["version"] = json!(element["version"].as_u64().unwrap_or(0).saturating_add(1));
    element["versionNonce"] = json!(now & 0x7fffffff);
    element["updated"] = json!(now);
    Ok(())
}

pub fn execute(path: &Path, name: &str, args: Value) -> Result<Value> {
    check_path(path)?;
    ensure!(
        !path.is_symlink(),
        "Choose the drawing itself rather than a symbolic link"
    );
    let original = read(path)?;
    SceneDocument::parse(&original)?;
    let mut scene: Value = serde_json::from_slice(&original)?;
    if name == "read_scene" {
        return Ok(scene);
    }
    ensure!(name == "draw", "Unknown drawing tool");
    let edit: Edit = serde_json::from_value(args)?;
    ensure!(
        (1..=512).contains(&(edit.elements.len() + edit.delete.len())),
        "Send 1 to 512 changes"
    );
    let elements = scene["elements"]
        .as_array_mut()
        .context("Missing elements")?;
    let mut by_id = HashMap::new();
    for (index, element) in elements.iter().enumerate() {
        let id = element["id"]
            .as_str()
            .context("Drawing contains an element without an ID")?;
        ensure!(
            by_id.insert(id.to_owned(), index).is_none(),
            "Drawing contains duplicate IDs"
        );
    }
    let mut touched = HashSet::new();
    for patch in &edit.elements {
        let id = patch["id"].as_str().context("An id is required")?;
        ensure!(
            !id.trim().is_empty() && touched.insert(id),
            "Missing or repeated id"
        );
        if let Some(&index) = by_id.get(id) {
            update_element(&mut elements[index], patch)?;
        } else {
            let mut element = Value::Null;
            update_element(&mut element, patch)?;
            elements.push(element);
        }
    }
    for id in &edit.delete {
        ensure!(touched.insert(id), "Repeated id");
        let item = &elements[*by_id.get(id).context("Unknown id")?];
        ensure!(item["locked"] != true, "Element is locked");
    }
    let deleted = edit
        .delete
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    elements.retain(|e| !e["id"].as_str().is_some_and(|id| deleted.contains(id)));
    let count = elements.len();
    let bytes = serde_json::to_vec(&scene)?;
    ensure!(bytes.len() as u64 <= MAX_BYTES, "Drawing exceeds 16 MiB");
    SceneDocument::parse(&bytes)?;
    let mut file = NamedTempFile::new_in(path.parent().context("Missing folder")?)?;
    file.as_file()
        .set_permissions(fs::metadata(path)?.permissions())?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    ensure!(
        read(path)? == original,
        "Drawing changed during the edit. Read it again and retry"
    );
    file.persist(path)?;
    Ok(json!({"changed":touched.len(),"elements":count}))
}

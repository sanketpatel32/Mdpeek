use std::{
    io::{self, BufRead, Read, Write},
    path::Path,
};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::drawing;

pub fn config(path: &Path) -> Result<String> {
    Ok(serde_json::to_string_pretty(&json!({
        "mcpServers":{"mdpeek":{"command":std::env::current_exe()?.to_str().context("Invalid program path")?,
            "args":["--draw-mcp",path.to_str().context("Invalid drawing path")?]}}
    }))?)
}

fn tools() -> Value {
    json!({"tools":[
        {"name":"read_scene","description":"Read the current Excalidraw scene, including element IDs, coordinates and styles.",
            "inputSchema":{"type":"object","properties":{},"additionalProperties":false}},
        {"name":"draw","description":"Apply up to 512 changes to the selected drawing. New IDs require type. Reuse an ID to change only the supplied fields. Coordinates are pixels, positive down and right. Line, arrow and freedraw points are relative to x,y and start at [0,0]. Use separate calls to show the drawing in stages.",
            "inputSchema":{"type":"object","additionalProperties":false,"properties":{
                "elements":{"type":"array","items":{"type":"object","required":["id"],"additionalProperties":false,"properties":{
                    "id":{"type":"string"},"type":{"enum":["rectangle","ellipse","diamond","text","line","arrow","freedraw"]},
                    "x":{"type":"number"},"y":{"type":"number"},"width":{"type":"number"},"height":{"type":"number"},
                    "angle":{"type":"number","description":"Radians"},"text":{"type":"string"},"fontSize":{"type":"number"},
                    "strokeColor":{"type":"string"},"backgroundColor":{"type":"string"},"strokeWidth":{"type":"number"},
                    "opacity":{"type":"number"},"roughness":{"enum":[0,1,2]},
                    "points":{"type":"array","items":{"type":"array","items":{"type":"number"},"minItems":2,"maxItems":2}}
                }}},
                "delete":{"type":"array","items":{"type":"string"},"description":"IDs to remove"}
            }}}
    ]})
}

fn rpc(path: &Path, request: Value, initialized: &mut bool) -> Option<Value> {
    let id = request.get("id")?;
    let error = |code, message| {
        Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}))
    };
    let params = &request["params"];
    let result = match request["method"].as_str()? {
        "initialize" => {
            *initialized = true;
            let version = params["protocolVersion"]
                .as_str()
                .filter(|v| matches!(*v, "2025-03-26" | "2025-06-18"))
                .unwrap_or("2025-11-25");
            json!({"protocolVersion":version,"capabilities":{"tools":{}},
                "serverInfo":{"name":"mdpeek","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        _ if !*initialized => return error(-32600, "Initialize the drawing connection first"),
        "tools/list" => tools(),
        "tools/call" => {
            let Some(name @ ("read_scene" | "draw")) = params["name"].as_str() else {
                return error(-32602, "Unknown drawing tool");
            };
            let result = drawing::execute(path, name, params["arguments"].clone());
            let failed = result.is_err();
            let text = match result {
                Ok(value) => value.to_string(),
                Err(err) => format!("{err:#}"),
            };
            json!({"isError":failed,"content":[{"type":"text","text":text}]})
        }
        _ => return error(-32601, "Method not found"),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

// One local stdio connection owns one path. Tool arguments never select a file.
fn serve(path: &Path) -> Result<()> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut initialized = false;
    loop {
        let mut line = Vec::new();
        if input
            .by_ref()
            .take(drawing::MAX_BYTES + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            break;
        }
        anyhow::ensure!(
            line.len() as u64 <= drawing::MAX_BYTES,
            "Message exceeds 16 MiB"
        );
        let reply = match serde_json::from_slice(&line) {
            Ok(request) => rpc(path, request, &mut initialized),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Invalid JSON"}}),
            ),
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}

pub fn run(mcp: bool) -> Result<()> {
    let mut args = std::env::args_os().skip(2);
    let file = args.next().context("Expected a .excalidraw path")?;
    let path = Path::new(&file);
    if mcp {
        return serve(path);
    }
    let result = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("create") => {
            drawing::create(path)?;
            json!({"created":true})
        }
        Some("read") => drawing::execute(path, "read_scene", json!({}))?,
        Some("draw") => {
            let input = match args.next() {
                Some(json) => serde_json::from_str(json.to_str().context("Expected UTF-8 JSON")?)?,
                None => serde_json::from_reader(io::stdin().take(drawing::MAX_BYTES + 1))?,
            };
            drawing::execute(path, "draw", input)?
        }
        _ => anyhow::bail!("Usage: mdpeek --draw FILE.excalidraw create|read|draw [JSON]"),
    };
    writeln!(io::stdout(), "{result}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_edits_one_drawing_in_batches() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("Live diagram.EXCALIDRAW");
        drawing::create(&path)?;
        assert!(drawing::create(&path).is_err());
        assert!(drawing::create(&dir.path().join("notes.md")).is_err());
        let mut ready = false;
        let mut request = |method: &str, params: Value| {
            rpc(
                &path,
                json!({"id":1,"jsonrpc":"2.0","method":method,"params":params}),
                &mut ready,
            )
            .unwrap()
        };
        assert!(request("tools/list", json!({}))["error"].is_object());
        assert_eq!(
            request("initialize", json!({"protocolVersion":"2025-06-18"}))["result"]["protocolVersion"],
            "2025-06-18"
        );
        assert_eq!(
            request("tools/list", json!({}))["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let mut draw = |args| {
            request("tools/call", json!({"name":"draw","arguments":args}))["result"]["isError"]
                == false
        };
        assert!(draw(json!({"elements":[
            {"id":"box","type":"rectangle","width":180},
            {"id":"label","type":"text","text":"Client"},
            {"id":"arrow","type":"arrow","points":[[0,0],[100,-60]]}
        ]})));
        let before = drawing::read(&path)?;
        for invalid in [
            json!({"elements":[{"id":"box","x":10},{"id":"arrow","points":[[2,3]]}]}),
            json!({"elements":[{"id":"box","x":10}],"delete":["missing"]}),
            json!({"delete":["box"],"path":"other.excalidraw"}),
            json!({"elements":[{"id":"box","type":"ellipse"}]}),
        ] {
            assert!(!draw(invalid));
            assert_eq!(drawing::read(&path)?, before);
        }
        assert!(draw(
            json!({"elements":[{"id":"box","x":-10},{"id":"label","text":"API"}],"delete":["arrow"]})
        ));
        let read = request("tools/call", json!({"name":"read_scene","arguments":{}}));
        let scene: Value =
            serde_json::from_str(read["result"]["content"][0]["text"].as_str().unwrap())?;
        let elements = scene["elements"].as_array().unwrap();
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0]["width"], 180);
        assert_eq!(elements[0]["x"], -10);
        assert_eq!(elements[1]["originalText"], "API");
        Ok(())
    }

    #[test]
    fn preserves_unknown_fields_and_refuses_broken_files() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("test.excalidraw");
        let scene = json!({"type":"excalidraw","version":2,"appState":{"gridSize":20},"files":{},
            "elements":[{"id":"a","type":"ellipse","customData":{"key":"value"}},{"id":"b","type":"rectangle","locked":true}]});
        std::fs::write(&file, scene.to_string())?;
        drawing::execute(&file, "draw", json!({"elements":[{"id":"a","y":200}]}))?;
        assert!(drawing::execute(&file, "draw", json!({"delete":["b"]})).is_err());
        let after = drawing::execute(&file, "read_scene", json!({}))?;
        assert_eq!(
            after["elements"][0]["customData"],
            scene["elements"][0]["customData"]
        );
        assert_eq!(after["appState"], scene["appState"]);
        std::fs::write(&file, b"{")?;
        assert!(drawing::execute(&file, "draw", json!({"delete":["a"]})).is_err());
        assert_eq!(drawing::read(&file)?, b"{");
        Ok(())
    }
}

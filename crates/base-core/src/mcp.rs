//! A server of the Model Context Protocol (MCP), so that an AI assistant (Claude Desktop, Claude Code and others) can draw with a
//! program: `lightcreator --mcp` (or `millcreator`, `pencreator`, `basecreator`) speaks JSON-RPC 2.0 on its standard input and output, as an MCP
//! client starts it. The way of the MCP server of SolidCraft (`crates/mcp-server`, MIT or Apache-2.0).
//!
//! **Only the tools of the drawing.** It works on a project file in memory: open or start one, add shapes, text and SVG drawings,
//! move, turn, scale and delete them, put them on layers, look at the picture, save. It has no tool for a machine (no connection, no
//! jog, no job, no G-code sent, no console), and it never opens a window: the program does not start, only this server runs. A
//! protected project is not opened.
//!
//! **It can be switched off** in *Program options* (next to the web server): the setting [`KEY_ON`] in the settings file of the
//! program. Switched off, `--mcp` does not start, and a server that runs already refuses every tool from then on.
use crate::geom::{Polyline, Pt, Rect, Xf};
use crate::project::Project;
use crate::scene::{Kind, Scene};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

/// The version of the protocol this server speaks (the client's own is taken when it asks for an older one it knows).
pub const PROTOCOL: &str = "2025-06-18";

/// The tools, each with what it does and its arguments (JSON Schema). All of them work on the drawing; none on a machine.
pub fn tools() -> Value {
    let num = |d: &str| json!({ "type": "number", "description": d });
    let ids = json!({ "type": "array", "items": { "type": "integer" }, "description": "The ids of the shapes (from `describe`); all shapes when left out" });
    let layer = json!({ "type": "integer", "minimum": 0, "description": "The layer (0 to 63); 0 when left out" });
    json!([
        { "name": "new_drawing", "description": "Start a new, empty drawing (the project in memory is dropped).", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "open_project", "description": "Open a project file (.cre) to work on. Protected projects are not opened.", "inputSchema": { "type": "object", "properties": { "path": { "type": "string" } }, "required": ["path"] } },
        { "name": "save_project", "description": "Save the drawing as a project file (.cre); the program opens it with its settings for the layers. Without a path, to the file it was opened from or saved to last.", "inputSchema": { "type": "object", "properties": { "path": { "type": "string" } } } },
        { "name": "describe", "description": "The shapes of the drawing: id, kind, layer and box (millimetres, x to the right and y down from the top left of the work area), and the box of all of them.", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "picture", "description": "A picture (PNG) of the outlines of the drawing, to see what it looks like.", "inputSchema": { "type": "object", "properties": { "size": { "type": "integer", "minimum": 64, "maximum": 1024, "description": "Pixels of the longer side; 512 when left out" } } } },
        { "name": "add_rectangle", "description": "Add a rectangle with its top left corner at (x, y).", "inputSchema": { "type": "object", "properties": { "x": num("mm"), "y": num("mm"), "width": num("mm"), "height": num("mm"), "layer": layer }, "required": ["x", "y", "width", "height"] } },
        { "name": "add_ellipse", "description": "Add an ellipse (a circle when width = height) with its centre at (cx, cy).", "inputSchema": { "type": "object", "properties": { "cx": num("mm"), "cy": num("mm"), "width": num("mm"), "height": num("mm"), "layer": layer }, "required": ["cx", "cy", "width", "height"] } },
        { "name": "add_polyline", "description": "Add a line through points, open or closed (a polygon).", "inputSchema": { "type": "object", "properties": { "points": { "type": "array", "items": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 }, "minItems": 2, "description": "[[x, y], ...] in mm" }, "closed": { "type": "boolean" }, "layer": layer }, "required": ["points"] } },
        { "name": "add_text", "description": "Add a text, its top left at (x, y); `size` is the height of the letters in mm. `list_fonts` gives the fonts.", "inputSchema": { "type": "object", "properties": { "x": num("mm"), "y": num("mm"), "text": { "type": "string" }, "size": num("mm, 10 when left out"), "font": { "type": "string" }, "bold": { "type": "boolean" }, "italic": { "type": "boolean" }, "layer": layer }, "required": ["x", "y", "text"] } },
        { "name": "add_svg", "description": "Add a drawing given as SVG text, its top left at (x, y) (0, 0 when left out).", "inputSchema": { "type": "object", "properties": { "svg": { "type": "string" }, "x": num("mm"), "y": num("mm"), "layer": layer }, "required": ["svg"] } },
        { "name": "move_shapes", "description": "Move shapes by (dx, dy) mm.", "inputSchema": { "type": "object", "properties": { "ids": ids, "dx": num("mm"), "dy": num("mm") }, "required": ["dx", "dy"] } },
        { "name": "rotate_shapes", "description": "Turn shapes by `degrees` (clockwise on the screen) round the middle of their box.", "inputSchema": { "type": "object", "properties": { "ids": ids, "degrees": num("degrees") }, "required": ["degrees"] } },
        { "name": "scale_shapes", "description": "Scale shapes round the middle of their box (`sy` = `sx` when left out).", "inputSchema": { "type": "object", "properties": { "ids": ids, "sx": num("factor"), "sy": num("factor") }, "required": ["sx"] } },
        { "name": "set_layer", "description": "Put shapes on a layer (the layers are the operations of the program: power, speed, depth...).", "inputSchema": { "type": "object", "properties": { "ids": ids, "layer": layer }, "required": ["layer"] } },
        { "name": "delete_shapes", "description": "Delete shapes.", "inputSchema": { "type": "object", "properties": { "ids": ids }, "required": ["ids"] } },
        { "name": "list_fonts", "description": "The fonts of the computer for `add_text` (those whose name has `query`, when given).", "inputSchema": { "type": "object", "properties": { "query": { "type": "string" } } } }
    ])
}

/// The drawing being worked on, and where it is kept.
#[derive(Default)]
pub struct Session {
    pub project: Project,
    pub path: Option<std::path::PathBuf>,
}

fn f(a: &Value, k: &str) -> Option<f64> {
    a.get(k).and_then(Value::as_f64).filter(|v| v.is_finite())
}

fn need(a: &Value, k: &str) -> Result<f64, String> {
    f(a, k).ok_or_else(|| format!("`{k}` (a number) is needed"))
}

fn layer_of(a: &Value) -> Result<usize, String> {
    let l = a.get("layer").and_then(Value::as_u64).unwrap_or(0) as usize;
    if l >= crate::layers::LAYER_COUNT {
        return Err(format!("the layer is 0 to {}", crate::layers::LAYER_COUNT - 1));
    }
    Ok(l)
}

impl Session {
    fn chosen(&self, a: &Value) -> Vec<u64> {
        match a.get("ids").and_then(Value::as_array) {
            Some(v) => v.iter().filter_map(Value::as_u64).filter(|id| self.project.scene.shape(*id).is_some()).collect(),
            None => self.project.scene.shapes.iter().map(|s| s.id).collect(),
        }
    }

    fn transform(&mut self, ids: &[u64], xf: impl Fn(Rect) -> Xf) -> Result<String, String> {
        let b = self.project.scene.bounds_of(ids).ok_or("no shapes")?;
        let m = xf(b);
        let mut n = 0;
        for id in ids {
            if let Some(s) = self.project.scene.unlocked_mut(*id) {
                s.xf = s.xf.then(m);
                n += 1;
            }
        }
        Ok(format!("{n} shapes changed"))
    }

    fn added(&self, id: u64) -> String {
        let b = self.project.scene.shape(id).and_then(|s| s.bounds());
        match b {
            Some(b) => format!("added shape {id}: box {:.2},{:.2} to {:.2},{:.2} mm", b.min.x, b.min.y, b.max.x, b.max.y),
            None => format!("added shape {id}"),
        }
    }

    /// Run the tool `name` with `args`: its text, or its picture (PNG), or what went wrong.
    pub fn call(&mut self, name: &str, args: &Value) -> Result<Reply, String> {
        let a = args;
        let text = |s: String| Ok(Reply::Text(s));
        match name {
            "new_drawing" => {
                *self = Session::default();
                text("a new, empty drawing".into())
            }
            "open_project" => {
                let path = a.get("path").and_then(Value::as_str).ok_or("`path` is needed")?;
                let t = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
                if crate::protect::is_sealed(&t) {
                    return Err("the project is protected with a password: it is not opened here".into());
                }
                self.project = Project::from_json(&t)?;
                self.path = Some(path.into());
                text(format!("opened {path}: {} shapes", self.project.scene.shapes.len()))
            }
            "save_project" => {
                let path = a.get("path").and_then(Value::as_str).map(std::path::PathBuf::from).or_else(|| self.path.clone()).ok_or("`path` is needed: the drawing has no file yet")?;
                if std::fs::read_to_string(&path).is_ok_and(|t| crate::protect::is_sealed(&t)) {
                    return Err("that file is a protected project: it is not overwritten".into());
                }
                crate::autosave::write_atomic(&path, &self.project.to_json())?;
                self.path = Some(path.clone());
                text(format!("saved {}", path.display()))
            }
            "describe" => {
                let shapes: Vec<Value> = self
                    .project
                    .scene
                    .shapes
                    .iter()
                    .take(500)
                    .map(|s| {
                        let kind = match &s.kind {
                            Kind::Rect { .. } => "rectangle",
                            Kind::Ellipse { .. } => "ellipse",
                            Kind::Path(_) => "path",
                            Kind::Bezier(_) => "curves",
                            Kind::Image(_) => "picture",
                            Kind::Text(_) => "text",
                        };
                        let b = s.bounds().map(|b| [b.min.x, b.min.y, b.max.x, b.max.y].map(|v| (v * 100.0).round() / 100.0));
                        let mut o = json!({ "id": s.id, "kind": kind, "layer": s.layer, "box": b });
                        if let Kind::Text(t) = &s.kind {
                            o["text"] = json!(t.text);
                        }
                        o
                    })
                    .collect();
                let all = self.project.scene.shapes.iter().filter_map(|s| s.bounds()).reduce(Rect::union).map(|b| [b.min.x, b.min.y, b.max.x, b.max.y]);
                let more = self.project.scene.shapes.len().saturating_sub(500);
                text(serde_json::to_string_pretty(&json!({ "file": self.path, "shapes": shapes, "more_shapes": more, "box_of_all": all })).unwrap_or_default())
            }
            "picture" => {
                let size = a.get("size").and_then(Value::as_u64).unwrap_or(512).clamp(64, 1024) as u32;
                crate::thumbnail::png_sized(&self.project.scene, size).map(Reply::Png).ok_or_else(|| "the drawing is empty".into())
            }
            "add_rectangle" => {
                let (w, h) = (need(a, "width")?, need(a, "height")?);
                if w <= 0.0 || h <= 0.0 {
                    return Err("the width and the height must be above 0".into());
                }
                let id = self.project.scene.add(layer_of(a)?, Kind::Rect { w, h }, Xf::translate(need(a, "x")?, need(a, "y")?));
                text(self.added(id))
            }
            "add_ellipse" => {
                let (w, h) = (need(a, "width")?, need(a, "height")?);
                if w <= 0.0 || h <= 0.0 {
                    return Err("the width and the height must be above 0".into());
                }
                let id = self.project.scene.add(layer_of(a)?, Kind::Ellipse { w, h }, Xf::translate(need(a, "cx")? - w / 2.0, need(a, "cy")? - h / 2.0));
                text(self.added(id))
            }
            "add_polyline" => {
                let pts: Vec<Pt> = a
                    .get("points")
                    .and_then(Value::as_array)
                    .ok_or("`points` is needed")?
                    .iter()
                    .filter_map(|p| Some(Pt::new(p.get(0)?.as_f64()?, p.get(1)?.as_f64()?)))
                    .filter(|p| p.x.is_finite() && p.y.is_finite())
                    .collect();
                if pts.len() < 2 {
                    return Err("at least two points [x, y] are needed".into());
                }
                let closed = a.get("closed").and_then(Value::as_bool).unwrap_or(false);
                let id = self.project.scene.add(layer_of(a)?, Kind::Path(vec![Polyline::new(pts, closed)]), Xf::IDENTITY);
                text(self.added(id))
            }
            "add_text" => {
                let s = a.get("text").and_then(Value::as_str).ok_or("`text` is needed")?;
                let mut t = crate::text::TextData { text: s.into(), ..Default::default() };
                if let Some(size) = f(a, "size") {
                    t.size = size.clamp(0.5, 1000.0);
                }
                if let Some(font) = a.get("font").and_then(Value::as_str) {
                    let fonts = crate::text::families();
                    t.family = fonts.iter().find(|f| f.eq_ignore_ascii_case(font)).cloned().ok_or_else(|| format!("no font {font} on this computer (see list_fonts)"))?;
                }
                t.bold = a.get("bold").and_then(Value::as_bool).unwrap_or(false);
                t.italic = a.get("italic").and_then(Value::as_bool).unwrap_or(false);
                let id = self.project.scene.add(layer_of(a)?, Kind::Text(t), Xf::translate(need(a, "x")?, need(a, "y")?));
                text(self.added(id))
            }
            "add_svg" => {
                let svg = a.get("svg").and_then(Value::as_str).ok_or("`svg` is needed")?;
                let mut part: Scene = crate::svg::read_scene(svg.as_bytes())?;
                let layer = layer_of(a)?;
                let b = part.shapes.iter().filter_map(|s| s.bounds()).reduce(Rect::union).ok_or("the SVG has no outlines")?;
                let m = Xf::translate(f(a, "x").unwrap_or(0.0) - b.min.x, f(a, "y").unwrap_or(0.0) - b.min.y);
                for s in &mut part.shapes {
                    s.xf = s.xf.then(m);
                    s.layer = layer;
                }
                let ids = self.project.scene.append(part, crate::layers::LAYER_COUNT - 1);
                text(format!("added {} shapes: {:?}", ids.len(), ids))
            }
            "move_shapes" => {
                let ids = self.chosen(a);
                let (dx, dy) = (need(a, "dx")?, need(a, "dy")?);
                self.transform(&ids, |_| Xf::translate(dx, dy)).map(Reply::Text)
            }
            "rotate_shapes" => {
                let ids = self.chosen(a);
                let r = need(a, "degrees")?.to_radians();
                self.transform(&ids, |b| Xf::rotate_about(r, Pt::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0))).map(Reply::Text)
            }
            "scale_shapes" => {
                let ids = self.chosen(a);
                let sx = need(a, "sx")?;
                let sy = f(a, "sy").unwrap_or(sx);
                if sx == 0.0 || sy == 0.0 {
                    return Err("a scale of 0 would flatten the shapes".into());
                }
                self.transform(&ids, |b| Xf::scale_about(sx, sy, Pt::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0))).map(Reply::Text)
            }
            "set_layer" => {
                let ids = self.chosen(a);
                let layer = layer_of(a)?;
                let mut n = 0;
                for id in &ids {
                    if let Some(s) = self.project.scene.unlocked_mut(*id) {
                        s.layer = layer;
                        n += 1;
                    }
                }
                text(format!("{n} shapes on layer {layer}"))
            }
            "delete_shapes" => {
                let ids: Vec<u64> = a.get("ids").and_then(Value::as_array).ok_or("`ids` is needed")?.iter().filter_map(Value::as_u64).collect();
                let before = self.project.scene.shapes.len();
                self.project.scene.shapes.retain(|s| s.locked || !ids.contains(&s.id));
                text(format!("{} shapes deleted", before - self.project.scene.shapes.len()))
            }
            "list_fonts" => {
                let q = a.get("query").and_then(Value::as_str).unwrap_or("").to_lowercase();
                let list: Vec<String> = crate::text::families().into_iter().filter(|f| f.to_lowercase().contains(&q)).take(300).collect();
                text(list.join("\n"))
            }
            _ => Err(format!("no tool {name}")),
        }
    }
}

/// What a tool gives back.
pub enum Reply {
    Text(String),
    Png(Vec<u8>),
}

/// The answer to one message of the client (`None` for a notification, which has no answer).
pub fn answer(session: &mut Session, server: &str, version: &str, msg: &Value) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let ok = |result: Value| Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    let err = |code: i64, message: &str| Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }));
    match method {
        "initialize" => {
            let asked = msg.pointer("/params/protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL);
            let protocol = if ["2024-11-05", "2025-03-26", "2025-06-18"].contains(&asked) { asked } else { PROTOCOL };
            ok(json!({
                "protocolVersion": protocol,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": server, "version": version },
                "instructions": format!("{server} drawing tools: build a drawing in millimetres (x to the right, y down from the top left of the work area), look at it with `picture`, and save it as a .cre project that {server} opens. Shapes go on layers 0 to 63, which are the operations of the program. There are no tools for machines.")
            }))
        }
        "ping" => ok(json!({})),
        "tools/list" => ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = msg.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
            let args = msg.pointer("/params/arguments").cloned().unwrap_or(json!({}));
            match session.call(name, &args) {
                Ok(Reply::Text(t)) => ok(json!({ "content": [{ "type": "text", "text": t }] })),
                Ok(Reply::Png(png)) => {
                    use base64::Engine;
                    ok(json!({ "content": [{ "type": "image", "data": base64::engine::general_purpose::STANDARD.encode(png), "mimeType": "image/png" }] }))
                }
                Err(e) => ok(json!({ "content": [{ "type": "text", "text": e }], "isError": true })),
            }
        }
        "resources/list" => ok(json!({ "resources": [] })),
        "prompts/list" => ok(json!({ "prompts": [] })),
        _ => err(-32601, &format!("no method {method}")),
    }
}

/// Serve on standard input and output until the client closes them: one JSON message a line.
/// The key of the setting (in `app.ron`, with the settings of the web server) that allows the MCP server: `"0"` switches it off.
pub const KEY_ON: &str = "mcp_on";

/// Whether the settings (the text of `app.ron`, a map of key / value strings) allow the MCP server: yes unless switched off.
pub fn allowed_by(settings_text: &str) -> bool {
    let map: std::collections::HashMap<String, String> = ron::from_str(settings_text).unwrap_or_default();
    map.get(KEY_ON).is_none_or(|v| v != "0")
}

/// Whether the settings of the program `server` (LightCreator, MillCreator...) allow the MCP server. Read anew each time, so that
/// switching it off counts at once; no settings file (the program never ran) means allowed.
pub fn allowed(server: &str) -> bool {
    let Some(base) = crate::paths::base_dir() else { return true };
    match std::fs::read_to_string(crate::paths::settings_file(&base, &server.to_lowercase())) {
        Ok(text) => allowed_by(&text),
        Err(_) => true,
    }
}

/// What a client hears when the server is switched off.
fn switched_off(server: &str) -> String {
    format!("The MCP server of {server} is switched off. Switch it on in {server}: Program options, MCP server.")
}

pub fn serve(server: &str, version: &str) {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    let mut session = Session::default();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) if msg.get("method").and_then(Value::as_str) == Some("tools/call") && msg.get("id").is_some() && !allowed(server) => {
                Some(json!({ "jsonrpc": "2.0", "id": msg["id"], "result": { "content": [{ "type": "text", "text": switched_off(server) }], "isError": true } }))
            }
            Ok(msg) => answer(&mut session, server, version, &msg),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("not JSON: {e}") } })),
        };
        if let Some(r) = reply {
            if writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
}

/// `<program> --mcp`: serve and return the exit code; `None` when the arguments do not ask for it (the program starts as usual).
pub fn cli(args: &[String], server: &str, version: &str) -> Option<i32> {
    if args.get(1).map(String::as_str) != Some("--mcp") {
        return None;
    }
    if !allowed(server) {
        eprintln!("{}", switched_off(server));
        return Some(2);
    }
    serve(server, version);
    Some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(s: &mut Session, id: u64, name: &str, args: Value) -> Value {
        answer(s, "LightCreator", "v0", &json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } })).unwrap()
    }

    /// Allowed unless the setting says "0"; settings that cannot be read do not switch it off.
    #[test]
    fn the_setting_switches_it_off() {
        assert!(allowed_by(r#"{"api_on":"1"}"#));
        assert!(allowed_by(r#"{"mcp_on":"1"}"#));
        assert!(!allowed_by(r#"{"api_on":"0","mcp_on":"0"}"#));
        assert!(allowed_by("not ron"));
        assert!(allowed_by(""));
    }

    /// The tools are those of the drawing only: none of them reaches a machine.
    #[test]
    fn there_is_no_tool_for_a_machine() {
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert!(names.len() >= 10);
        for bad in ["connect", "jog", "home", "send", "job", "run", "start", "stop", "console", "gcode", "machine", "laser_on", "spindle", "serial", "port"] {
            assert!(names.iter().all(|n| !n.contains(bad)), "{bad} in {names:?}");
        }
        for t in tools().as_array().unwrap() {
            assert_eq!(t["inputSchema"]["type"], "object", "{}", t["name"]);
        }
    }

    /// The handshake, a drawing made with the tools, its picture, a save and the file opened again.
    #[test]
    fn a_drawing_is_made_saved_and_opened_again() {
        let mut s = Session::default();
        let init = answer(&mut s, "LightCreator", "v1.2.3", &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-03-26" } })).unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "LightCreator");
        assert!(answer(&mut s, "x", "v", &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none(), "no answer to a notification");
        assert_eq!(answer(&mut s, "x", "v", &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap()["result"]["tools"], tools());
        call(&mut s, 3, "add_rectangle", json!({ "x": 10, "y": 10, "width": 80, "height": 40, "layer": 2 }));
        call(&mut s, 4, "add_ellipse", json!({ "cx": 50, "cy": 30, "width": 20, "height": 20 }));
        call(&mut s, 5, "add_polyline", json!({ "points": [[0, 0], [10, 0], [5, 8]], "closed": true }));
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20mm" height="20mm" viewBox="0 0 20 20"><path d="M0 0 L20 0 L20 20 Z"/></svg>"#;
        let r = call(&mut s, 6, "add_svg", json!({ "svg": svg, "x": 100, "y": 100 }));
        assert!(r["result"]["isError"].is_null(), "{r}");
        assert_eq!(s.project.scene.shapes.len(), 4);
        let r = call(&mut s, 7, "move_shapes", json!({ "ids": [1], "dx": 5, "dy": 0 }));
        assert_eq!(r["result"]["content"][0]["text"], "1 shapes changed");
        let b = s.project.scene.shape(1).unwrap().bounds().unwrap();
        assert!((b.min.x - 15.0).abs() < 1e-6 && s.project.scene.shape(1).unwrap().layer == 2);
        let pic = call(&mut s, 8, "picture", json!({ "size": 128 }));
        assert_eq!(pic["result"]["content"][0]["type"], "image");
        let err = call(&mut s, 9, "add_rectangle", json!({ "x": 0, "y": 0, "width": -1, "height": 4 }));
        assert_eq!(err["result"]["isError"], true);
        let unknown = answer(&mut s, "x", "v", &json!({ "jsonrpc": "2.0", "id": 10, "method": "nothing" })).unwrap();
        assert_eq!(unknown["error"]["code"], -32601);
        let dir = std::env::temp_dir().join(format!("mcp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("made.cre");
        let r = call(&mut s, 11, "save_project", json!({ "path": file.display().to_string() }));
        assert!(r["result"]["isError"].is_null(), "{r}");
        let mut t = Session::default();
        let r = call(&mut t, 12, "open_project", json!({ "path": file.display().to_string() }));
        assert_eq!(r["result"]["content"][0]["text"], format!("opened {}: 4 shapes", file.display()));
        let d = call(&mut t, 13, "describe", json!({}));
        assert!(d["result"]["content"][0]["text"].as_str().unwrap().contains("\"rectangle\""));
        // A protected project is neither opened nor overwritten.
        let sealed = crate::protect::Protection::with_kdf(&crate::protect::random_password(), None, crate::protect::Kdf { m_kib: 8, t: 1, p: 1 }).unwrap().seal(&t.project.to_json());
        let prot = dir.join("protected.cre");
        std::fs::write(&prot, &sealed).unwrap();
        assert_eq!(call(&mut t, 14, "open_project", json!({ "path": prot.display().to_string() }))["result"]["isError"], true);
        assert_eq!(call(&mut t, 15, "save_project", json!({ "path": prot.display().to_string() }))["result"]["isError"], true);
        assert_eq!(std::fs::read_to_string(&prot).unwrap(), sealed);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

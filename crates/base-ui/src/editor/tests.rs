//! Tests of the editor against a minimal host (a scene and an editor state, nothing else).
use super::*;
use crate::clipart_ui::{ClipGallery, ClipHost, ClipState};
use base_core::geom::Xf;
use base_core::scene::{Kind, Scene};

const CAT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2,2L22,2L22,12L2,12Z M5,15L19,15L19,22L5,22Z"/></svg>"##;
const BUILTIN: crate::clipart_ui::Builtin = &[("Animals", "cat", CAT_SVG)];

struct Host {
    scene: Scene,
    ed: EditorState,
    status: String,
    undo: Vec<Scene>,
    clip: ClipState,
    calibration: Option<([base_core::geom::Pt; 4], f32)>,
    cam: Option<base_core::camimg::CameraSource>,
    changed: usize,
    frames: u64,
    /// The picture in the clipboard of the system, as the tests set it (never the real one).
    clip_img: Option<crate::clip_image::ClipImage>,
    /// The sheets a nesting opened, when the test lets it open any.
    sheets: Option<Vec<Vec<base_core::scene::Shape>>>,
    /// The no-go zones the editor gave, when the test lets it make any.
    zones: Option<Vec<base_core::zones::Zone>>,
    /// The ghosts of the other side of a two-sided job, already turned over.
    ghosts: Vec<base_core::scene::Shape>,
    /// The panes of the central area, when the test has them.
    panes: Option<crate::work_panes::Panes>,
}

impl Default for Host {
    fn default() -> Host {
        // Never touch the real user library in tests.
        let dir = std::env::temp_dir().join(format!("base-ui-clip-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        Host { scene: Scene::default(), ed: EditorState::default(), status: String::new(), undo: vec![], clip: ClipState::with_builtin(base_core::clipart::Library::open(dir), BUILTIN), calibration: None, cam: None, changed: 0, frames: 0, clip_img: None, sheets: None, zones: None, ghosts: vec![], panes: None }
    }
}

impl ClipHost for Host {
    fn clip(&self) -> &ClipState {
        &self.clip
    }
    fn clip_mut(&mut self) -> &mut ClipState {
        &mut self.clip
    }
}

impl EditorHost for Host {
    fn ed(&self) -> &EditorState {
        &self.ed
    }
    fn panes_mut(&mut self) -> Option<&mut crate::work_panes::Panes> {
        self.panes.as_mut()
    }
    fn ed_mut(&mut self) -> &mut EditorState {
        &mut self.ed
    }
    fn scene(&self) -> &Scene {
        &self.scene
    }
    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
    fn layer_visible(&self, layer: usize) -> bool {
        layer != 9
    }
    fn ghost_shapes(&self) -> Vec<base_core::scene::Shape> {
        self.ghosts.clone()
    }
    fn overlay_calibration(&self) -> Option<([base_core::geom::Pt; 4], f32)> {
        self.calibration
    }
    fn overlay_changed(&mut self) {
        self.changed += 1;
    }
    fn overlay_camera(&mut self) -> Option<&mut base_core::camimg::CameraSource> {
        self.cam.as_mut()
    }
    fn live_camera(&mut self, _ctx: &egui::Context) -> Option<u64> {
        self.frames += 1;
        Some(self.frames)
    }
    fn background_camera_image(&self) -> Option<(egui::ColorImage, String)> {
        self.cam.as_ref()?;
        Some((egui::ColorImage::from_rgba_unmultiplied([4, 2], &[255u8; 32]), "cam".to_string()))
    }
    fn checkpoint(&mut self) {
        self.undo.push(self.scene.clone());
    }
    fn touch(&mut self) {}
    fn undo(&mut self) {}
    fn redo(&mut self) {}
    fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    fn can_redo(&self) -> bool {
        false
    }
    fn drop_checkpoint(&mut self) {
        self.undo.pop();
    }
    fn open_shape_generators(&mut self) {}
    fn open_online_clipart_search(&mut self, _ctx: &egui::Context) {}
    fn say(&mut self, msg: String) {
        self.status = msg;
    }
    fn can_add_sheets(&self) -> bool {
        self.sheets.is_some()
    }
    fn add_sheets(&mut self, sheets: Vec<Vec<base_core::scene::Shape>>) -> usize {
        let n = sheets.len();
        self.sheets.get_or_insert_default().extend(sheets);
        n
    }
    fn can_add_zones(&self) -> bool {
        self.zones.is_some()
    }
    fn add_zones(&mut self, zones: Vec<base_core::zones::Zone>) {
        self.zones.get_or_insert_default().extend(zones);
    }
    fn said(&self) -> &str {
        &self.status
    }
    fn work_size(&self) -> (f64, f64) {
        (200.0, 100.0)
    }
    fn clipboard_image(&self) -> Option<crate::clip_image::ClipImage> {
        self.clip_img.clone()
    }
    fn set_clipboard_image(&mut self, img: crate::clip_image::ClipImage) {
        self.clip_img = Some(img);
    }
    fn units(&self) -> base_core::units::Units {
        base_core::units::Units::Mm
    }
    fn workspace_fill(&self) -> egui::Color32 {
        egui::Color32::DARK_GRAY
    }
    fn bed_fill(&self) -> egui::Color32 {
        egui::Color32::WHITE
    }
    fn shape_color(&self, layer: usize) -> Option<egui::Color32> {
        self.layer_visible(layer).then_some(egui::Color32::BLACK)
    }
    fn layer_color(&self, _layer: usize) -> egui::Color32 {
        egui::Color32::BLACK
    }
}

fn host_with_two_rects() -> (Host, u64, u64) {
    let mut h = Host::default();
    let a = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
    let b = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 0.0));
    (h, a, b)
}

#[test]
fn commands_select_group_move_copy_and_delete() {
    let (mut h, a, b) = host_with_two_rects();
    h.select_all();
    assert_eq!(h.ed.sel, vec![a, b]);
    h.group_selection();
    assert_eq!(h.scene.group_of(a).len(), 2);
    h.transform_selection(Xf::translate(5.0, 0.0));
    assert!((h.sel_bounds().unwrap().min.x - 5.0).abs() < 1e-9);
    h.duplicate();
    assert_eq!(h.scene.shapes.len(), 4);
    assert_ne!(h.scene.shapes[2].group, h.scene.shapes[0].group, "pasted groups are new groups");
    h.delete_selection();
    assert_eq!(h.scene.shapes.len(), 2);
    assert!(h.ed.sel.is_empty());
}

#[test]
fn locked_shapes_survive_delete_and_a_hidden_layer_cannot_be_picked() {
    let (mut h, a, b) = host_with_two_rects();
    h.scene.shape_mut(a).unwrap().locked = true;
    h.ed.sel = vec![a, b];
    h.delete_selection();
    assert_eq!(h.scene.shapes.len(), 1);
    assert_eq!(h.ed.sel, vec![a]);
    h.scene.shape_mut(a).unwrap().layer = 9;
    assert_eq!(h.hit_shape(base_core::geom::Pt::new(5.0, 5.0)), None);
}

#[test]
fn node_editing_bakes_the_transform_and_removes_nodes() {
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Ellipse { w: 20.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    h.ed.sel = vec![id];
    h.nodes_prepare();
    let nodes = |h: &Host| match &h.scene.shape(id).unwrap().kind {
        Kind::Bezier(cs) => cs[0].nodes.len(),
        _ => 0,
    };
    assert_eq!(nodes(&h), 4);
    h.ed.node_sel = vec![(id, 0, 0)];
    h.delete_nodes();
    assert_eq!(nodes(&h), 3);
    h.nodes_insert(Some(((id, 0, 1), 0.5)));
    assert_eq!(nodes(&h), 4);
    h.ed.sel.clear();
    h.start_node_edit();
    assert!(h.status.contains("Select a shape first"));
}

#[test]
fn the_canvas_draws_and_a_shape_is_created_by_the_tool_state() {
    let (mut h, _, _) = host_with_two_rects();
    h.ed.sel = vec![1];
    let ctx = egui::Context::default();
    for tool in [Tool::Select, Tool::Node, Tool::Rect, Tool::Pen] {
        h.ed.tool = tool;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    }
    assert!(h.ed.canvas_avail.0 > 50.0, "the canvas knows its size");
    // The pen finishes a line into a shape on the active layer.
    h.ed.pen_pts = vec![base_core::geom::Pt::new(0.0, 0.0), base_core::geom::Pt::new(10.0, 10.0)];
    let before = h.scene.shapes.len();
    h.finish_pen(false);
    assert_eq!(h.scene.shapes.len(), before + 1);
}

#[test]
fn placing_a_picture_uses_the_active_layer_scales_centres_groups_and_can_be_undone() {
    let mut h = Host::default();
    h.ed.active_layer = 5;
    h.clip.size_mm = 30.0;
    h.place_clip(CAT_SVG, "cat");
    assert!(!h.ed.sel.is_empty());
    assert!(h.scene.shapes.iter().all(|s| s.layer == 5));
    let b = h.scene.bounds_of(&h.ed.sel).unwrap();
    assert!((b.width().max(b.height()) - 30.0).abs() < 1e-6);
    assert!(b.center().dist(base_core::geom::Pt::new(100.0, 50.0)) < 1e-6, "the middle of the 200 x 100 work area");
    assert_eq!(h.undo.len(), 1);
    // A broken picture changes nothing and leaves no undo step behind.
    h.place_clip(b"<svg", "broken");
    assert_eq!(h.undo.len(), 1);
    assert!(h.status.contains("Import failed"), "{}", h.status);
}

#[test]
fn user_pictures_mix_with_shipped_ones_per_category() {
    let mut h = Host::default();
    let svg = String::from_utf8_lossy(CAT_SVG).to_string();
    h.clip.lib.add(&svg, "my cat", "Animals", "https://x.org/cat.svg", "CC0", "me").unwrap();
    h.clip.lib.add(&svg, "my dog", "Pets", "https://x.org/dog.svg", "MIT", "me").unwrap();
    h.clip.reload();
    let cats = h.clip.categories();
    assert!(cats.contains(&"Animals".to_string()) && cats.contains(&"Pets".to_string()));
    assert_eq!(h.clip.user_svgs.len(), 2);
    h.clip.lib.set_category("my-dog", "Animals").unwrap();
    assert!(h.clip.lib.items.iter().all(|c| c.category == "Animals"));
    assert!(h.clip.user_categories().contains(&"Animals".to_string()));
}

#[test]
fn the_gallery_panel_draws() {
    let mut h = Host::default();
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::CentralPanel::no_frame().show(ui, |ui| h.clipart_panel(ui));
    });
    out.textures_delta.clear();
}

#[test]
fn the_shared_bars_and_the_properties_sections_draw() {
    let (mut h, a, _) = host_with_two_rects();
    let ctx = egui::Context::default();
    let mut shown = vec![];
    for sel in [vec![], vec![a]] {
        h.ed.sel = sel;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            control_name(&h, ui);
            grid_toggles(&mut h, ui);
            selection_size(&h, ui);
            zoom_and_cursor(&h, ui);
            shown.push(properties_sections(&mut h, ui));
        });
        out.textures_delta.clear();
    }
    // A frame may run in more than one pass: the first is without a selection, the last with one.
    assert!(!shown[0] && *shown.last().unwrap(), "the sections need a selection: {shown:?}");
}

/// The negative of a picture is in Properties of every program: it can be undone and a locked picture stays as it is.
#[test]
fn the_negative_of_the_selected_picture_is_in_the_properties_and_can_be_undone() {
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "p".into(), px_w: 2, px_h: 2, gray: vec![0; 4], w: 10.0, h: 10.0, invert: false };
    let id = h.scene.add(0, Kind::Image(im), Xf::IDENTITY);
    h.ed.sel = vec![id];
    let negative = |s: &Scene| matches!(s.shape(id).map(|s| &s.kind), Some(Kind::Image(m)) if m.invert);
    super::props::set_negative(&mut h, id, true);
    assert!(negative(&h.scene));
    assert_eq!(h.undo.len(), 1, "one step of undo");
    assert!(!negative(&h.undo[0]), "the step keeps the picture as it was");
    h.scene.shape_mut(id).unwrap().locked = true;
    h.undo.clear();
    super::props::set_negative(&mut h, id, false);
    assert!(negative(&h.scene), "a locked picture does not change");
    assert!(h.undo.is_empty());
    // The section draws the option for a picture.
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        assert!(properties_sections(&mut h, ui));
    });
    out.textures_delta.clear();
}

#[test]
fn auto_join_makes_one_closed_path_of_separate_lines_and_close_only_closes_what_is_near() {
    use base_core::geom::{Polyline, Pt};
    let mut h = Host::default();
    let line = |a: (f64, f64), b: (f64, f64)| Kind::Path(vec![Polyline::new(vec![Pt::new(a.0, a.1), Pt::new(b.0, b.1)], false)]);
    let mut ids = vec![];
    for (a, b) in [((0.0, 0.0), (20.0, 0.0)), ((20.0, 0.0), (20.0, 10.0)), ((20.0, 10.0), (0.0, 10.0)), ((0.0, 10.0), (0.05, 0.0))] {
        ids.push(h.scene.add(0, line(a, b), Xf::IDENTITY));
    }
    h.ed.sel = ids.clone();
    // A tolerance smaller than the gap of 0.05: the lines join into one open path.
    EditorShapeOps::join_selected(&mut h, 0.01, true);
    assert_eq!(h.scene.shapes.len(), 1, "{}", h.status);
    let open = match &h.scene.shapes[0].kind {
        Kind::Bezier(cs) => !cs[0].closed,
        _ => false,
    };
    assert!(open, "the gap is wider than the tolerance");
    // Close it with a tolerance that is wide enough.
    h.ed.sel = vec![h.scene.shapes[0].id];
    EditorShapeOps::join_selected(&mut h, 0.1, false);
    assert!(matches!(&h.scene.shapes[0].kind, Kind::Bezier(cs) if cs[0].closed));
    // Nothing to do on a closed path: said so, the scene is as it was.
    let before = h.scene.shapes.len();
    h.ed.sel = vec![h.scene.shapes[0].id];
    EditorShapeOps::join_selected(&mut h, 0.1, true);
    assert_eq!(h.scene.shapes.len(), before);
    assert!(h.status.contains("Nothing"), "{}", h.status);
}

#[test]
fn dogbone_corners_are_added_to_the_selected_shapes_and_a_shape_without_corners_says_so() {
    use base_core::geom::{Polyline, Pt};
    let mut h = Host::default();
    let slot = h.scene.add(0, Kind::Rect { w: 30.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    h.ed.sel = vec![slot];
    EditorShapeOps::dogbone_selected(&mut h, 1.5, false);
    assert_eq!(h.scene.shapes.len(), 1);
    assert!(matches!(&h.scene.shapes[0].kind, Kind::Path(p) if p.len() == 1 && p[0].pts.len() > 4), "{}", h.status);
    assert!(h.status.contains("Notches added"), "{}", h.status);
    // A circle has no sharp corner.
    let round = Polyline::new((0..64).map(|i| { let a = i as f64 / 64.0 * std::f64::consts::TAU; Pt::new(50.0 + 5.0 * a.cos(), 50.0 + 5.0 * a.sin()) }).collect(), true);
    let id = h.scene.add(0, Kind::Path(vec![round]), Xf::IDENTITY);
    h.ed.sel = vec![id];
    let before = h.scene.shapes.len();
    EditorShapeOps::dogbone_selected(&mut h, 1.5, true);
    assert_eq!(h.scene.shapes.len(), before);
    assert!(h.status.contains("No sharp corners"), "{}", h.status);
}

#[test]
fn arrays_copy_the_selection_in_a_grid_and_round_a_circle() {
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
    h.ed.sel = vec![id];
    EditorDesign::grid_array(&mut h, 3, 2, 20.0, 15.0);
    assert_eq!(h.scene.shapes.len(), 6, "{}", h.status);
    assert_eq!(h.ed.sel.len(), 6, "originals and copies stay selected");
    let b = h.scene.bounds_of(&h.ed.sel.clone()).unwrap();
    assert!((b.max.x - 50.0).abs() < 1e-9 && (b.max.y - 25.0).abs() < 1e-9, "{b:?}");
    // A circle of four copies of one square, turned: the box of all of them is centred on the square's own centre... the square's centre is the centre of the circle.
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
    h.ed.sel = vec![id];
    EditorDesign::circle_array(&mut h, 4, 360.0, true);
    assert_eq!(h.scene.shapes.len(), 4);
    // Too many copies are refused and change nothing.
    EditorDesign::grid_array(&mut h, 200, 200, 1.0, 1.0);
    assert_eq!(h.scene.shapes.len(), 4);
    assert!(h.status.contains("2000"), "{}", h.status);
}

#[test]
fn copies_go_along_a_path_text_bends_and_lines_are_trimmed() {
    use base_core::geom::{Polyline, Pt};
    let mut h = Host::default();
    let sq = h.scene.add(0, Kind::Rect { w: 4.0, h: 4.0 }, Xf::translate(-2.0, -2.0));
    let path = h.scene.add(0, Kind::Path(vec![Polyline::new(vec![Pt::new(0.0, 0.0), Pt::new(40.0, 0.0)], false)]), Xf::IDENTITY);
    h.ed.sel = vec![sq, path];
    EditorDesign::copy_along_path(&mut h, 10.0, false);
    // Five copies (0, 10, 20, 30, 40) and the path; the original square became the first copy.
    assert_eq!(h.scene.shapes.len(), 6, "{}", h.status);
    // Trim: a line through a square keeps the part inside.
    let mut h = Host::default();
    let line = h.scene.add(0, Kind::Path(vec![Polyline::new(vec![Pt::new(-10.0, 5.0), Pt::new(30.0, 5.0)], false)]), Xf::IDENTITY);
    let region = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
    h.ed.sel = vec![line, region];
    EditorDesign::trim_by_shape(&mut h, true);
    let len: f64 = h.scene.shapes.iter().filter(|s| matches!(s.kind, Kind::Path(_))).flat_map(|s| s.polys()).map(|p| p.length()).sum();
    assert!((len - 10.0).abs() < 1e-6, "{len} {}", h.status);
    // Nothing selected for a path: said so.
    h.ed.sel.clear();
    EditorDesign::copy_along_path(&mut h, 10.0, false);
    assert!(h.status.contains("path"), "{}", h.status);
}

#[test]
fn duplicates_go_shapes_break_apart_and_simplify_and_a_nest_fits_the_area() {
    use base_core::geom::{Polyline, Pt};
    let mut h = Host::default();
    let a = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    let b = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    let c = h.scene.add(1, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    h.ed.sel = vec![a, b, c];
    EditorDesign::remove_duplicates(&mut h);
    assert_eq!(h.scene.shapes.len(), 2, "{}: the same shape on another layer stays", h.status);
    EditorDesign::remove_duplicates(&mut h);
    assert!(h.status.contains("no duplicates"), "{}", h.status);
    // A shape of two outlines breaks into two shapes.
    let two = Kind::Path(vec![Polyline::new(vec![Pt::new(0.0, 0.0), Pt::new(5.0, 0.0), Pt::new(5.0, 5.0)], true), Polyline::new(vec![Pt::new(20.0, 0.0), Pt::new(25.0, 0.0), Pt::new(25.0, 5.0)], true)]);
    let id = h.scene.add(0, two, Xf::IDENTITY);
    h.ed.sel = vec![id];
    EditorDesign::break_apart(&mut h);
    assert_eq!(h.ed.sel.len(), 2);
    // Simplify a line with points on it.
    let line = Kind::Path(vec![Polyline::new((0..=20).map(|i| Pt::new(i as f64, 0.0)).collect(), false)]);
    let id = h.scene.add(0, line, Xf::IDENTITY);
    h.ed.sel = vec![id];
    EditorDesign::simplify_selected(&mut h, 0.01);
    assert!(h.status.contains("21 points became 2"), "{}", h.status);
    // Nest three squares on a small area: they fit in a row and move there.
    let mut h = Host::default();
    let ids: Vec<u64> = (0..3).map(|i| h.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(100.0 * i as f64, 50.0))).collect();
    h.ed.sel = ids.clone();
    EditorDesign::nest_selected(&mut h, (70.0, 30.0), 2.0, false);
    let b = h.scene.bounds_of(&ids).unwrap();
    assert!(b.min.x.abs() < 1e-9 && b.min.y.abs() < 1e-9 && b.max.x <= 70.0 + 1e-9 && b.max.y <= 30.0 + 1e-9, "{b:?} {}", h.status);
    EditorDesign::nest_selected(&mut h, (30.0, 30.0), 2.0, false);
    assert!(h.status.contains("do not fit"), "{}", h.status);
}

#[test]
fn a_nest_by_the_real_outlines_keeps_groups_together_and_leaves_what_does_not_fit() {
    let mut h = Host::default();
    let ids: Vec<u64> = (0..4).map(|i| h.scene.add(0, Kind::Ellipse { w: 20.0, h: 20.0 }, Xf::translate(200.0 + 50.0 * i as f64, 150.0))).collect();
    // The last two are one part.
    let g = Some(99);
    for id in &ids[2..] {
        h.scene.shape_mut(*id).unwrap().group = g;
    }
    h.ed.sel = ids.clone();
    let gap = |h: &Host| h.scene.shape(ids[3]).unwrap().xf.e - h.scene.shape(ids[2]).unwrap().xf.e;
    let before = gap(&h);
    EditorDesign::nest_true_shape(&mut h, (100.0, 100.0), 2.0, 4, true);
    let b = h.scene.bounds_of(&ids).unwrap();
    assert!(b.min.x >= -1e-6 && b.min.y >= -1e-6 && b.max.x <= 100.0 + 1e-6 && b.max.y <= 100.0 + 1e-6, "{b:?} {}", h.status);
    assert!(h.status.contains("3 shapes nested"), "{}", h.status);
    // The group moved as one (a quarter turn may swap the axis of the distance).
    let (a, c) = (h.scene.shape(ids[2]).unwrap().bounds().unwrap().center(), h.scene.shape(ids[3]).unwrap().bounds().unwrap().center());
    assert!((a.dist(c) - before).abs() < 1e-6);
    // A tiny area: some stay where they are.
    let mut h2 = Host::default();
    let ids: Vec<u64> = (0..3).map(|i| h2.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(100.0 * i as f64, 50.0))).collect();
    h2.ed.sel = ids;
    EditorDesign::nest_true_shape(&mut h2, (50.0, 25.0), 2.0, 1, true);
    assert!(h2.status.contains("did not fit"), "{}", h2.status);
    assert_eq!(h2.scene.shapes.len(), 3, "without sheets nothing is taken away");
    // With sheets: what does not fit goes on new ones, nothing is lost and every sheet holds what fits.
    let mut h3 = Host { sheets: Some(vec![]), ..Host::default() };
    let ids: Vec<u64> = (0..5).map(|i| h3.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(100.0 * i as f64, 50.0))).collect();
    h3.ed.sel = ids;
    EditorDesign::nest_true_shape(&mut h3, (50.0, 25.0), 2.0, 1, true);
    let sheets = h3.sheets.clone().unwrap();
    let on_sheets: usize = sheets.iter().map(|s| s.len()).sum();
    assert!(!sheets.is_empty() && on_sheets + h3.scene.shapes.len() == 5, "{} {sheets:?}", h3.status);
    assert!(h3.status.contains("new sheet"), "{}", h3.status);
    for s in sheets.iter().flatten() {
        let b = s.bounds().unwrap();
        assert!(b.min.x >= -1e-6 && b.max.x <= 50.0 + 1e-6 && b.max.y <= 25.0 + 1e-6, "{b:?}");
    }
}

#[test]
fn serial_text_counts_up_and_a_code_is_put_on_the_page() {
    let mut h = Host::default();
    let t = h.scene.add(0, Kind::Text(base_core::text::TextData { text: "SN-{n}".into(), ..Default::default() }), Xf::translate(10.0, 10.0));
    h.ed.sel = vec![t];
    let texts = base_core::design::serial_texts("SN-{n}", 1, 1, 4, 3);
    EditorDesign::serial_text(&mut h, "SN-{n}", &texts, 2, 30.0, 15.0);
    assert_eq!(h.scene.shapes.len(), 4, "{}", h.status);
    let got: Vec<String> = h.scene.shapes.iter().filter_map(|s| if let Kind::Text(d) = &s.kind { Some(d.text.clone()) } else { None }).collect();
    assert_eq!(got, vec!["SN-001", "SN-002", "SN-003", "SN-004"]);
    // QR and Code 39 become path shapes; a bad Code 39 text is said.
    let mut h = Host::default();
    EditorDesign::make_code(&mut h, CodeKind::Qr, "hello", 30.0, 0.0);
    assert!(matches!(&h.scene.shapes[0].kind, Kind::Path(p) if !p.is_empty()), "{}", h.status);
    EditorDesign::make_code(&mut h, CodeKind::Code39, "ab-12", 0.5, 10.0);
    assert_eq!(h.scene.shapes.len(), 2);
    EditorDesign::make_code(&mut h, CodeKind::Code39, "a_b", 0.5, 10.0);
    assert_eq!(h.scene.shapes.len(), 2);
    assert!(h.status.contains("Code 39"), "{}", h.status);
}

#[test]
fn the_measure_window_reports_the_box_area_and_the_gap_of_two_shapes() {
    let mut h = Host::default();
    assert!(EditorDesign::measure_lines(&h)[0].contains("Select"));
    let a = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
    let b = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(30.0, 0.0));
    h.ed.sel = vec![a, b];
    let lines = EditorDesign::measure_lines(&h).join("\n");
    assert!(lines.contains("Width 40.000  Height 10.000"), "{lines}");
    assert!(lines.contains("Area 200.000"), "{lines}");
    assert!(lines.contains("Gap between the boxes: 20.000"), "{lines}");
    assert!(lines.contains("Between the centres: 30.000"), "{lines}");
}

/// A program that keeps the corners with the device: LightCreator. Without kept corners it is the case of the other programs.
#[test]
fn the_corners_kept_for_the_device_are_used_for_a_new_picture_and_win_over_the_reference_points() {
    use base_core::camimg::RefPoint;
    use base_core::geom::Pt;
    let ctx = egui::Context::default();
    let img = || egui::ColorImage::from_rgba_unmultiplied([4, 2], &[255u8; 32]);
    let kept = [Pt::new(1.0, 2.0), Pt::new(30.0, 2.0), Pt::new(30.0, 20.0), Pt::new(1.0, 20.0)];
    let mut h = Host::default();
    h.calibration = Some((kept, 0.25));
    h.set_background(&ctx, img(), "photo");
    let b = h.ed.background.as_ref().unwrap();
    assert_eq!((b.corners, b.opacity), (kept, 0.25), "the corners and the opacity of the device");
    // The live camera too, although the points would put the picture elsewhere.
    h.ed.background = None;
    let mut cam = base_core::camimg::CameraSource::url("cam", "http://x", 0);
    cam.reference = (0..4).map(|i| RefPoint { px: ([0.0, 4.0, 4.0, 0.0][i], [0.0, 0.0, 2.0, 2.0][i]), mm: ([5.0, 9.0, 9.0, 5.0][i], [5.0, 5.0, 9.0, 9.0][i]) }).collect();
    h.cam = Some(cam);
    h.ed.background_live = true;
    h.background_tick(&ctx);
    assert_eq!(h.ed.background.as_ref().unwrap().corners, kept);
    // Without kept corners the points do it.
    h.calibration = None;
    h.ed.background = None;
    h.background_tick(&ctx);
    assert!((h.ed.background.as_ref().unwrap().corners[2].x - 9.0).abs() < 1e-6);
    assert_eq!(h.changed, 0, "a frame of the camera is not a change by hand");
}

#[test]
fn a_background_picture_goes_under_the_drawing_with_its_corners_on_the_work_area_and_can_be_fitted_and_removed() {
    use base_core::geom::Pt;
    let ctx = egui::Context::default();
    let mut h = Host::default();
    let img = || egui::ColorImage::from_rgba_unmultiplied([4, 2], &[255u8; 32]);
    h.set_background(&ctx, img(), "plan.png");
    let (w, hh) = h.work_size();
    let b = h.ed.background.as_ref().unwrap();
    assert_eq!((b.name.as_str(), b.size, b.visible, b.edit), ("plan.png", (4, 2), true, false));
    assert_eq!(b.corners, [Pt::new(0.0, 0.0), Pt::new(w, 0.0), Pt::new(w, hh), Pt::new(0.0, hh)]);
    // Moved corners are kept for a picture of the same size (a new frame of a camera), and fitted again on request.
    h.ed.background.as_mut().unwrap().corners[2] = Pt::new(5.0, 6.0);
    h.set_background(&ctx, img(), "plan2.png");
    assert_eq!(h.ed.background.as_ref().unwrap().corners[2], Pt::new(5.0, 6.0));
    h.fit_background();
    assert_eq!(h.ed.background.as_ref().unwrap().corners[2], Pt::new(w, hh));
    // It is drawn (with the handles when they can be dragged) and the window opens and closes.
    h.ed.background.as_mut().unwrap().edit = true;
    h.ed.show_background = true;
    for _ in 0..2 {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| h.canvas(ui));
            h.background_window(ui.ctx());
        });
        out.textures_delta.clear();
    }
    assert!(h.ed.show_background);
}

#[test]
fn the_perspective_map_puts_the_middle_of_the_picture_in_the_middle_of_a_skewed_quad() {
    use base_core::geom::Pt;
    let square = [Pt::new(0.0, 0.0), Pt::new(10.0, 0.0), Pt::new(10.0, 10.0), Pt::new(0.0, 10.0)];
    let m = super::background_ui::quad_map(&square, 0.5, 0.25);
    assert!((m.x - 5.0).abs() < 1e-9 && (m.y - 2.5).abs() < 1e-9, "{m:?}");
    // Corners go to the corners of any quad.
    let quad = [Pt::new(1.0, 1.0), Pt::new(9.0, 2.0), Pt::new(8.0, 9.0), Pt::new(0.0, 7.0)];
    for ((u, v), c) in [((0.0, 0.0), quad[0]), ((1.0, 0.0), quad[1]), ((1.0, 1.0), quad[2]), ((0.0, 1.0), quad[3])] {
        let p = super::background_ui::quad_map(&quad, u, v);
        assert!((p.x - c.x).abs() < 1e-9 && (p.y - c.y).abs() < 1e-9);
    }
}

#[test]
fn the_insert_menu_chooses_the_same_tools_as_the_palette() {
    use crate::menu::{std_entries, Entry, StdAct};
    let tools: Vec<Tool> = std_entries::insert_tools().into_iter().filter_map(|e| if let Entry::Item(StdAct::Tool(t), _, _) = e { Some(t) } else { None }).collect();
    assert_eq!(tools, [Tool::Rect, Tool::Ellipse, Tool::Triangle, Tool::Star, Tool::Polygon, Tool::Heart, Tool::Spiral, Tool::Line, Tool::Pen, Tool::Text]);
    let mut h = Host::default();
    h.ed.pen_pts.push(base_core::geom::Pt { x: 1.0, y: 1.0 });
    StdAct::Tool(Tool::Polygon).run(&mut h);
    assert_eq!(h.ed.tool, Tool::Polygon);
    assert!(h.ed.show_shape_popup && h.ed.pen_pts.is_empty(), "like a click on the palette: the polygon form opens and a half-drawn line is dropped");
    assert_eq!(StdAct::Tool(Tool::Polygon).checked(&h), Some(true));
    assert_eq!(StdAct::Tool(Tool::Star).checked(&h), Some(false));
}

impl crate::layer_bar::LayerBarHost for Host {
    fn layer_label(&self, layer: usize) -> String {
        if layer == 0 { "A very long name of the first layer".to_string() } else { format!("Layer {layer}") }
    }
    fn open_layer_options(&mut self, _layer: usize) {}
}

#[test]
fn the_names_of_the_layers_with_shapes_can_be_shown_beside_the_colours() {
    let mut h = Host::default();
    h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
    h.scene.add(3, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 0.0));
    let ctx = egui::Context::default();
    let mut input = egui::RawInput::default();
    input.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 60.0)));
    let texts = |h: &mut Host| {
        let mut out = ctx.run_ui(input.clone(), |ui| crate::layer_bar::layer_bar(h, ui));
        out.textures_delta.clear();
        out.shapes.iter().filter_map(|s| if let egui::epaint::Shape::Text(t) = &s.shape { Some(t.galley.text().to_string()) } else { None }).collect::<Vec<_>>()
    };
    assert!(!h.ed.grid_prefs.layer_names, "off by default");
    let plain = texts(&mut h);
    assert!(!plain.iter().any(|t| t.starts_with("Layer ") || t.starts_with("A very")), "only the colours: {plain:?}");
    h.ed.grid_prefs.layer_names = true;
    texts(&mut h);
    let shown = texts(&mut h);
    assert!(shown.iter().any(|t| t == "Layer 3"), "{shown:?}");
    assert!(shown.iter().any(|t| t.ends_with('…') && t.starts_with("A very long")), "a long name is cut: {shown:?}");
    assert!(!shown.iter().any(|t| t == "Layer 1"), "a layer without shapes has no name: {shown:?}");
}


/// The tool palette, the arrange bar and the colours of the layers are greyed out while a tab that is only looked at (the preview, the G-code, the camera, a
/// tab of the program) is in front of the pane used last, and work again when a drawing is in front.
#[test]
fn the_bars_are_greyed_out_when_no_drawing_is_in_front() {
    use crate::work_panes::{Content, Pane, Panes};
    let ctx = egui::Context::default();
    let (mut h, a, _) = host_with_two_rects();
    h.ed.sel = vec![a];
    let enabled = |h: &mut Host| -> (usize, usize) {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::Panel::left("tools").exact_size(52.0).resizable(false).show(ui, |ui| super::tool_palette(h, ui));
            egui::Panel::right("arrange").exact_size(40.0).resizable(false).show(ui, |ui| super::arrange_bar(h, ui));
            egui::Panel::bottom("layers").exact_size(30.0).resizable(false).show(ui, |ui| crate::layer_bar::layer_bar(h, ui));
        });
        out.textures_delta.clear();
        ctx.viewport(|v| {
            let clickable: Vec<_> = v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click()).copied()).collect();
            (clickable.len(), clickable.iter().filter(|w| w.enabled).count())
        })
    };
    let (all, on) = enabled(&mut h);
    assert!(all > 10 && on > 10, "a program without panes: the bars work ({on} of {all})");
    let mut panes = Panes::default();
    panes.panes = vec![Pane::new(vec![Content::Doc(0), Content::Preview]), Pane { place: 1, ..Pane::new(vec![Content::Extra(1)]) }];
    h.panes = Some(panes);
    let (_, on) = enabled(&mut h);
    assert!(on > 10, "the drawing in front: the bars work");
    for front in [(0, 1), (1, 0)] {
        let p = h.panes.as_mut().unwrap();
        p.focus = front.0;
        p.panes[front.0].sel = front.1;
        let (all, on) = enabled(&mut h);
        assert!(all > 10 && on == 0, "{front:?}: the preview or a tab of the program in front, nothing of the bars works ({on} of {all})");
    }
    // Back to the drawing in the first pane.
    let p = h.panes.as_mut().unwrap();
    p.focus = 0;
    p.panes[0].sel = 0;
    assert!(enabled(&mut h).1 > 10);
}

/// Escape does the editor's work and stays in the input for a question or a pick that is open too; the other keys are used up.
#[test]
fn escape_stays_for_what_else_is_open() {
    let ctx = egui::Context::default();
    let (mut h, a, _) = host_with_two_rects();
    h.ed.sel = vec![a];
    let key = |k: egui::Key| egui::RawInput {
        events: vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }],
        ..Default::default()
    };
    let mut seen = false;
    let mut out = ctx.run_ui(key(egui::Key::Escape), |ui| {
        super::plain_keys(&mut h, ui.ctx(), true);
        seen = ui.input(|i| i.key_pressed(egui::Key::Escape));
    });
    out.textures_delta.clear();
    assert!(h.ed.sel.is_empty(), "the selection is cleared");
    assert!(seen, "and whatever comes later in the frame still sees the key");
    let mut out = ctx.run_ui(key(egui::Key::R), |ui| {
        super::plain_keys(&mut h, ui.ctx(), true);
        seen = ui.input(|i| i.key_pressed(egui::Key::R));
    });
    out.textures_delta.clear();
    assert_eq!(h.ed.tool, Tool::Rect);
    assert!(!seen, "a letter of a tool is used up");
}

/// The texts of the polygon window are found by the shared table alone, in the languages of the table and of the files.
#[test]
fn the_new_rows_of_the_table_are_found() {
    use crate::i18n::{tr_in, Lang};
    for text in ["Swap the light and the dark parts of the picture", "Load preset", "Number of sides", "Number of turns", "Polygon", "Spiral", "Arrange", "Save G-code", "Drag on the work area to draw it."] {
        for lang in [Lang::Pl, Lang::Es] {
            assert_ne!(tr_in(lang, text), text, "{text} in {lang:?}");
        }
    }
}

/// The width of a window over a few frames: it must not change on its own.
fn window_widths(ctx: &egui::Context, frames: usize, mut draw: impl FnMut(&egui::Context)) -> Vec<f32> {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1800.0, 1100.0));
    (0..frames)
        .map(|_| {
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| draw(&ui.ctx().clone()));
            out.textures_delta.clear();
            // The window opens in the middle of the screen.
            ctx.layer_id_at(screen.center()).and_then(|l| ctx.memory(|m| m.area_rect(l.id))).map_or(0.0, |r| r.width())
        })
        .collect()
}

/// The image dialog in Polish, whose "Rotate and flip" row is wider than its column: the window once grew by that much every frame
/// up to the width of the screen. The language is the same for the whole program, so this runs in a process of its own (below).
#[test]
#[ignore = "run by the_image_dialog_keeps_its_width_in_a_longer_language in a process of its own"]
fn image_dialog_width_in_polish() {
    if std::env::var_os("BASE_UI_ALONE").is_none() {
        return;
    }
    crate::i18n::set_lang(crate::i18n::Lang::Pl);
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "1793909638446.jpeg".into(), px_w: 96, px_h: 102, gray: vec![128; 96 * 102], w: 188.0, h: 200.0, invert: false };
    h.ed.img_dlg = Some(ImgDlg::new(None, im));
    let ctx = egui::Context::default();
    let w = window_widths(&ctx, 30, |ctx| h.image_dialogs(ctx));
    assert!(w[3] > 500.0 && w[3] < 1200.0 && w.windows(2).skip(3).all(|p| p[0] == p[1]), "{w:?}");
}

#[test]
fn the_image_dialog_keeps_its_width_in_a_longer_language() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "editor::tests::image_dialog_width_in_polish", "--ignored", "--nocapture"])
        .env("BASE_UI_ALONE", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string() + String::from_utf8_lossy(&out.stderr).as_ref();
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}

#[test]
fn the_image_dialog_keeps_its_width() {
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "a picture with a rather long file name of many words.jpeg".into(), px_w: 40, px_h: 30, gray: vec![128; 1200], w: 40.0, h: 30.0, invert: false };
    h.ed.img_dlg = Some(ImgDlg::new(None, im));
    let ctx = egui::Context::default();
    let w = window_widths(&ctx, 30, |ctx| h.image_dialogs(ctx));
    assert!(w[3] > 500.0 && w[3] < 1200.0 && w.windows(2).skip(3).all(|p| p[0] == p[1]), "{w:?}");
}


/// Typing on the work area: a click with the text tool puts a cursor there and no word; the letters come where it stands; taking the
/// last one away leaves the text waiting; a text without letters goes with another tool, as if it had never been there.
#[test]
fn a_text_is_typed_on_the_work_area() {
    use super::canvas::EditorCanvas;
    let mut h = Host::default();
    h.ed.view.auto_fit = false;
    h.ed.view.need_fit = false;
    h.ed.view.zoom = 4.0;
    h.ed.view.pan = egui::vec2(20.0, 20.0);
    h.ed.tool = Tool::Text;
    let ctx = egui::Context::default();
    let time = std::cell::Cell::new(0.0);
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        time.set(time.get() + 0.5);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0))), time: Some(time.get()), events, focused: true, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            egui::Panel::right("props").exact_size(330.0).show(ui, |ui| super::properties_sections(h, ui));
            egui::CentralPanel::default().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    let click = |h: &mut Host, pos: egui::Pos2| {
        for pressed in [true, false] {
            frame(h, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
        }
        frame(h, vec![]);
    };
    let write = |h: &mut Host, s: &str| {
        frame(h, vec![egui::Event::Text(s.into())]);
        frame(h, vec![]);
    };
    let key = |h: &mut Host, k: egui::Key| {
        frame(h, vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]);
        frame(h, vec![]);
    };
    let text = |h: &Host| h.scene.shapes.iter().map(|s| match &s.kind { Kind::Text(t) => t.text.clone(), _ => "?".into() }).collect::<Vec<_>>();
    frame(&mut h, vec![]);
    let at = egui::pos2(150.0, 200.0);
    click(&mut h, at);
    assert_eq!(text(&h), [""], "no word is there");
    assert!(ctx.egui_wants_keyboard_input() && h.sel_bounds().is_none());
    // Another tool: it is gone, and there is nothing to undo.
    h.ed.tool = Tool::Select;
    frame(&mut h, vec![]);
    assert!(h.scene.shapes.is_empty() && h.undo.is_empty() && h.ed.text_edit.is_none() && h.ed.sel.is_empty());
    // Typed, with one step to undo it all.
    h.ed.tool = Tool::Text;
    click(&mut h, at);
    write(&mut h, "T");
    write(&mut h, "or");
    key(&mut h, egui::Key::ArrowLeft);
    write(&mut h, "x");
    assert_eq!(text(&h), ["Toxr"], "the letters go where the cursor is");
    assert!(h.undo[0].shapes.is_empty() && h.undo.iter().skip(1).all(|s| s.shapes.len() == 1));
    // All taken away: the text waits, also when a button of Properties is used, and takes new letters.
    key(&mut h, egui::Key::Delete);
    for _ in 0..5 {
        key(&mut h, egui::Key::Backspace);
    }
    assert_eq!(text(&h), [""], "Backspace in an empty text does not delete it");
    click(&mut h, egui::pos2(1190.0, 890.0));
    assert!(text(&h) == [""] && ctx.egui_wants_keyboard_input(), "the keyboard comes back");
    write(&mut h, "Nowy");
    assert_eq!(text(&h), ["Nowy"]);
    // A click before the first letter puts the cursor there; a drag over the letters selects them, and typing replaces them.
    let b = h.sel_bounds().unwrap();
    let on = |h: &Host, x: f64| h.w2s(h.ed.canvas_origin, Pt::new(x, b.center().y));
    let (left, right) = (on(&h, b.min.x + 0.1), on(&h, b.max.x + 0.5));
    click(&mut h, left);
    assert_eq!(h.scene.shapes.len(), 1, "a click on the text makes no other one");
    write(&mut h, "!");
    assert_eq!(text(&h), ["!Nowy"]);
    let (left, right) = (left - egui::vec2(3.0, 0.0), right + egui::vec2(12.0, 0.0));
    frame(&mut h, vec![egui::Event::PointerMoved(left), egui::Event::PointerButton { pos: left, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
    frame(&mut h, vec![egui::Event::PointerMoved(left + egui::vec2(20.0, 0.0))]);
    frame(&mut h, vec![egui::Event::PointerMoved(right)]);
    frame(&mut h, vec![egui::Event::PointerButton { pos: right, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
    write(&mut h, "Z");
    assert_eq!(text(&h), ["Z"], "the selected letters are replaced");
    // A click beside it begins another text; left empty, it goes when the first one is clicked.
    click(&mut h, egui::pos2(500.0, 600.0));
    assert_eq!(text(&h), ["Z", ""]);
    let z = h.scene.shapes[0].bounds().unwrap().center();
    let z = h.w2s(h.ed.canvas_origin, z);
    click(&mut h, z);
    assert_eq!(text(&h), ["Z"]);
    // Escape ends it; a double click with the select tool opens it again.
    let mut out = ctx.run_ui(egui::RawInput { events: vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }], ..Default::default() }, |ui| super::keys::plain_keys(&mut h, ui.ctx(), true));
    out.textures_delta.clear();
    assert!(h.ed.tool == Tool::Select && h.ed.sel.len() == 1 && h.ed.text_edit.is_none());
    for pressed in [true, false, true, false] {
        time.set(time.get() - 0.45);
        frame(&mut h, vec![egui::Event::PointerMoved(z), egui::Event::PointerButton { pos: z, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() }]);
    }
    assert!(h.ed.tool == Tool::Text && h.ed.text_edit.is_some());
    key(&mut h, egui::Key::End);
    write(&mut h, "o");
    assert_eq!(text(&h), ["Zo"]);
}

/// The list of fonts of the text tool: open it with a click, then the arrows go down and up through it and change the font of
/// the text at once; the list shows ten fonts.
#[test]
fn the_arrows_change_the_font_in_the_open_list_and_it_shows_ten() {
    let fams = base_core::text::families();
    if fams.len() < 12 {
        return; // a machine with almost no fonts
    }
    let mut h = Host::default();
    let mut t = base_core::text::TextData::default();
    t.family = fams[0].clone();
    let id = h.scene.add(0, Kind::Text(t), Xf::translate(0.0, 0.0));
    h.ed.sel = vec![id];
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 900.0));
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::default().show(ui, |ui| super::text_ui::section(h, ui));
        });
        out.textures_delta.clear();
    };
    let family = |h: &Host| match &h.scene.shape(id).unwrap().kind {
        Kind::Text(t) => t.family.clone(),
        _ => unreachable!(),
    };
    frame(&mut h, vec![]);
    frame(&mut h, vec![]);
    // The button of the list: the first clickable widget about 190 points wide (with its arrow) under the text field.
    let button = ctx.viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click()).map(|w| w.rect)).find(|r| r.width() > 185.0 && r.width() < 240.0)).expect("the font button");
    let at = button.center();
    frame(&mut h, vec![egui::Event::PointerMoved(at)]);
    frame(&mut h, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }, egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }]);
    frame(&mut h, vec![]);
    frame(&mut h, vec![egui::Event::PointerMoved(egui::pos2(490.0, 890.0))]);
    let key = |k: egui::Key| vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
    frame(&mut h, key(egui::Key::ArrowDown));
    assert_eq!(family(&h), fams[1], "down: the next font");
    frame(&mut h, key(egui::Key::ArrowDown));
    frame(&mut h, key(egui::Key::ArrowUp));
    assert_eq!(family(&h), fams[1], "up: back one");
    // Ten names of the list are inside the popup at once, not more.
    let names: Vec<egui::Rect> = ctx.viewport(|v| {
        v.prev_pass.widgets.layers().filter(|(l, _)| l.order != egui::Order::Background).flat_map(|(_, w)| w.iter().map(|w| w.rect)).collect()
    });
    let row = names.iter().filter(|r| r.height() > 10.0 && r.height() < 30.0 && r.width() > 100.0).map(|r| r.height()).fold(0.0, f32::max);
    let layer = ctx.viewport(|v| v.prev_pass.widgets.layers().map(|(l, _)| *l).find(|l| l.order != egui::Order::Background)).expect("the popup layer");
    let popup = ctx.memory(|m| m.area_rect(layer.id)).expect("the popup's place");
    assert!(row > 0.0, "the list is open");
    // A row and the space under it.
    let seen = popup.height() / (row + ctx.global_style().spacing.item_spacing.y);
    assert!((10.5..13.5).contains(&seen), "about ten names and the search field: {seen} rows of {row}");
    // Beside each name a sample of the font, made for the names in sight a few at a time.
    for _ in 0..4 {
        frame(&mut h, vec![]);
    }
    let (made, pictures) = super::text_ui::samples_made(&ctx);
    assert!((10..=30).contains(&made) && pictures >= 8, "samples of the fonts in sight only: {made} made, {pictures} pictures");
}

/// The picture of the import window zooms and moves as in the trace window: the zoom button, a drag, a double click.
#[test]
fn the_picture_of_the_import_window_zooms_and_moves() {
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "p.png".into(), px_w: 80, px_h: 60, gray: vec![128; 4800], w: 80.0, h: 60.0, invert: false };
    h.ed.img_dlg = Some(ImgDlg::new(None, im));
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0));
    let mut t = 0.0;
    let mut frame = |h: &mut Host, events: Vec<egui::Event>| {
        t += 0.05;
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), time: Some(t), events, ..Default::default() }, |ui| h.image_dialogs(&ui.ctx().clone()));
        out.textures_delta.clear();
    };
    let press = |at: egui::Pos2, down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
    for _ in 0..3 {
        frame(&mut h, vec![]);
    }
    // The zoom-in button: the first square clickable widget of about 26 points in the window.
    let button = ctx.viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.order != egui::Order::Background).flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click()).map(|w| w.rect)).find(|r| (r.width() - r.height()).abs() < 4.0 && r.width() > 20.0 && r.width() < 34.0)).expect("the zoom-in button");
    frame(&mut h, vec![egui::Event::PointerMoved(button.center())]);
    frame(&mut h, vec![press(button.center(), true), press(button.center(), false)]);
    frame(&mut h, vec![]);
    assert!((h.ed.img_dlg.as_ref().unwrap().view.zoom - 1.5).abs() < 1e-6, "zoomed in by the button");
    // A drag in the picture (above the buttons) moves it.
    let a = button.center() + egui::vec2(150.0, -200.0);
    frame(&mut h, vec![egui::Event::PointerMoved(a)]);
    frame(&mut h, vec![press(a, true)]);
    for i in 1..=5 {
        frame(&mut h, vec![egui::Event::PointerMoved(a + egui::vec2(8.0 * i as f32, 4.0 * i as f32))]);
    }
    frame(&mut h, vec![press(a + egui::vec2(40.0, 20.0), false)]);
    let pan = h.ed.img_dlg.as_ref().unwrap().view.pan;
    assert!(pan.x > 10.0 && pan.y > 5.0, "moved by the drag: {pan:?}");
    // A double click shows the whole picture again.
    let b = a + egui::vec2(40.0, 20.0);
    frame(&mut h, vec![press(b, true), press(b, false)]);
    frame(&mut h, vec![press(b, true), press(b, false)]);
    frame(&mut h, vec![]);
    assert_eq!(h.ed.img_dlg.as_ref().unwrap().view, super::image_ui::PictureView::default());
}

fn clip(w: u32, h: u32, v: u8) -> crate::clip_image::ClipImage {
    crate::clip_image::ClipImage { w, h, rgba: [v, v, v, 255].repeat((w * h) as usize) }
}

/// A picture in the clipboard of the system opens the import window on Paste; shapes copied in the program after it are pasted
/// as shapes, and a picture that came later wins again.
#[test]
fn paste_opens_the_import_window_for_a_picture_and_keeps_the_copied_shapes() {
    let (mut h, a, _) = host_with_two_rects();
    h.clip_img = Some(clip(40, 20, 0));
    h.paste();
    let d = h.ed.img_dlg.take().expect("the import window");
    assert_eq!((d.base.px_w, d.base.px_h), (40, 20));
    assert!((d.base.w - 50.0).abs() < 1e-9, "the longer side is half the shorter side of the work area");
    // Shapes copied now are pasted as shapes while the same picture stays in the clipboard.
    h.ed.sel = vec![a];
    h.copy();
    let n = h.scene.shapes.len();
    h.paste();
    assert!(h.ed.img_dlg.is_none() && h.scene.shapes.len() == n + 1, "the shapes");
    // Another picture comes into the clipboard: it is pasted.
    h.clip_img = Some(clip(10, 30, 200));
    h.paste();
    assert_eq!(h.ed.img_dlg.as_ref().map(|d| (d.base.px_w, d.base.px_h)), Some((10, 30)));
    // Nothing in the clipboard of the system: the shapes as always.
    h.ed.img_dlg = None;
    h.clip_img = None;
    h.paste();
    assert!(h.ed.img_dlg.is_none() && h.scene.shapes.len() == n + 2);
}

/// Ctrl/Cmd+V over the canvas arrives as a paste event: a picture opens the import window, text pastes the copied shapes.
#[test]
fn a_paste_event_over_the_canvas_pastes_a_picture_or_the_shapes() {
    let (mut h, a, _) = host_with_two_rects();
    let ctx = egui::Context::default();
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h, vec![]);
    let img = egui::ColorImage::new([6, 4], vec![egui::Color32::BLACK; 24]);
    frame(&mut h, vec![egui::Event::PasteImage(std::sync::Arc::new(img))]);
    assert_eq!(h.ed.img_dlg.as_ref().map(|d| (d.base.px_w, d.base.px_h, d.base.gray[0])), Some((6, 4, 0)));
    h.ed.img_dlg = None;
    h.ed.sel = vec![a];
    h.copy();
    let n = h.scene.shapes.len();
    frame(&mut h, vec![egui::Event::Paste("some text".into())]);
    assert_eq!(h.scene.shapes.len(), n + 1, "the copied shapes");
}

fn open_path(h: &mut Host, pts: &[(f64, f64)]) -> u64 {
    let c = base_core::bezier::Contour { nodes: pts.iter().map(|(x, y)| base_core::bezier::Node::corner(base_core::geom::Pt::new(*x, *y))).collect(), closed: false };
    h.scene.add(0, Kind::Bezier(vec![c]), Xf::IDENTITY)
}

fn contours(h: &Host, id: u64) -> Vec<base_core::bezier::Contour> {
    match h.scene.shape(id).map(|s| &s.kind) {
        Some(Kind::Bezier(cs)) => cs.clone(),
        _ => vec![],
    }
}

/// The letters of the node tool act on the selected nodes, and do not switch to the tools that have the same letters.
#[test]
fn the_keys_of_the_node_tool_edit_the_nodes_and_keep_the_tool() {
    let mut h = Host::default();
    let id = open_path(&mut h, &[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (30.0, 0.0)]);
    h.ed.sel = vec![id];
    h.ed.tool = Tool::Node;
    let ctx = egui::Context::default();
    let press = |h: &mut Host, k: egui::Key| {
        let ev = vec![egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
        let mut out = ctx.run_ui(egui::RawInput { events: ev, ..Default::default() }, |ui| super::keys::plain_keys(h, ui.ctx(), true));
        out.textures_delta.clear();
    };
    h.ed.node_sel = vec![(id, 0, 0)];
    press(&mut h, egui::Key::S);
    assert!(contours(&h, id)[0].seg_is_curve(0), "S: a curve");
    h.ed.node_sel = vec![(id, 0, 0)];
    press(&mut h, egui::Key::L);
    assert!(!contours(&h, id)[0].seg_is_curve(0), "L: a line");
    h.ed.node_sel = vec![(id, 0, 0)];
    press(&mut h, egui::Key::I);
    assert_eq!(contours(&h, id)[0].nodes.len(), 5, "I: a node inserted");
    h.ed.node_sel = vec![(id, 0, 1)];
    press(&mut h, egui::Key::D);
    assert_eq!(contours(&h, id)[0].nodes.len(), 4, "D: deleted");
    h.ed.node_sel = vec![(id, 0, 1)];
    press(&mut h, egui::Key::C);
    press(&mut h, egui::Key::R);
    h.ed.node_sel = vec![(id, 0, 2)];
    press(&mut h, egui::Key::B);
    assert_eq!(contours(&h, id).len(), 2, "B: cut in two");
    assert_eq!(h.ed.tool, Tool::Node, "none of the letters switched the tool");
    h.ed.tool = Tool::Select;
    press(&mut h, egui::Key::R);
    assert_eq!(h.ed.tool, Tool::Rect, "outside the node tool R is still the rectangle");
}

/// I puts the new node under the pointer when that is on the line, also with nothing selected; beside the line, or on a node, it goes
/// in the middle of the segment after the selected node.
#[test]
fn the_key_i_inserts_a_node_under_the_pointer() {
    let mut h = Host::default();
    let id = open_path(&mut h, &[(0.0, 0.0), (100.0, 0.0), (200.0, 0.0)]);
    h.ed.sel = vec![id];
    h.ed.tool = Tool::Node;
    h.ed.view.zoom = 1.0;
    let ctx = egui::Context::default();
    let press = |h: &mut Host, x: f64, y: f64| {
        h.ed.cursor_mm = Some(base_core::geom::Pt::new(x, y));
        let ev = vec![egui::Event::Key { key: egui::Key::I, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
        let mut out = ctx.run_ui(egui::RawInput { events: ev, ..Default::default() }, |ui| super::keys::plain_keys(h, ui.ctx(), true));
        out.textures_delta.clear();
        contours(h, id)[0].nodes.iter().map(|n| n.p.x.round() as i64).collect::<Vec<_>>()
    };
    assert_eq!(press(&mut h, 120.0, 50.0), [0, 100, 200], "beside the line with nothing selected: nothing");
    assert_eq!(press(&mut h, 130.0, 2.0), [0, 100, 130, 200]);
    assert_eq!(h.ed.node_sel, [(id, 0, 2)], "the new node is selected");
    h.ed.node_sel = vec![(id, 0, 0)];
    assert_eq!(press(&mut h, 30.0, 40.0), [0, 50, 100, 130, 200], "beside the line: the middle");
    h.ed.node_sel = vec![(id, 0, 1)];
    assert_eq!(press(&mut h, 101.0, 0.0), [0, 50, 75, 100, 130, 200], "on a node: the middle too");
    // The pointer wins over the segment that was clicked before.
    h.ed.node_sel.clear();
    h.ed.active_seg = Some((id, 0, 0));
    assert_eq!(press(&mut h, 180.0, 0.0), [0, 50, 75, 100, 130, 180, 200]);
}

/// A node dropped onto another one: the end of a path on its other end closes it, an end of another path joins the two.
#[test]
fn a_node_dropped_on_another_joins_them() {
    let mut h = Host::default();
    let a = open_path(&mut h, &[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.2, 0.1)]);
    let b = open_path(&mut h, &[(50.0, 0.0), (60.0, 0.0)]);
    let c = open_path(&mut h, &[(60.1, 0.1), (70.0, 10.0)]);
    h.ed.sel = vec![a, b, c];
    assert!(h.join_dropped_node((a, 0, 3), 0.5));
    assert!(contours(&h, a)[0].closed && contours(&h, a)[0].nodes.len() == 3);
    assert!(h.join_dropped_node((b, 0, 1), 0.5));
    assert_eq!(contours(&h, b)[0].nodes.len(), 3, "the two paths are one");
    assert!(h.scene.shape(c).is_none() && !h.ed.sel.contains(&c), "the emptied shape is gone");
    assert!(!h.join_dropped_node((b, 0, 0), 0.5), "nothing near");
}

#[test]
fn an_svg_from_lightburn_brings_its_picture_and_every_export_format_is_written() {
    use crate::editor::{EditorImages, Exchange};
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/../base-core/tests/fixtures/interchange/zdjecie.svg");
    let mut h = Host::default();
    h.import_drawing_path(std::path::PathBuf::from(fixture));
    assert_eq!(h.scene.shapes.len(), 1, "{}", h.said());
    assert!(h.scene.shapes[0].is_image());
    assert_eq!(h.ed.sel.len(), 1);
    h.scene.add(0, Kind::Rect { w: 10.0, h: 20.0 }, Xf::translate(5.0, 5.0));
    let names = |l: usize| format!("L{l}");
    let colors = |_: usize| [0, 0, 0];
    let cut = |_: usize| None;
    let info = base_core::lightburn::LayerInfo { name: &names, color: &colors, cut: &cut };
    for f in Exchange::ALL {
        let ext = if f == Exchange::LightBurn { "lbrn" } else { "x" };
        let text = f.write(&h.scene, &[], (400.0, 400.0), std::path::Path::new(&format!("a.{ext}")), &info);
        let ok = match f {
            Exchange::Dxf => text.contains("AC1021"),
            Exchange::DxfLegacy => text.contains("AC1009"),
            Exchange::Illustrator => text.starts_with("%!PS-Adobe") && !text.contains("Bitmap"),
            Exchange::LightBurn => text.contains("<LightBurnProject") && text.contains("FormatVersion=\"0\"") && text.contains("Type=\"Bitmap\""),
            Exchange::MillMage => text.contains("<MillMageProject") && text.contains("LayerIndex") && text.contains("Type=\"Bitmap\""),
        };
        assert!(ok, "{f:?}");
    }
}

#[test]
fn the_ruler_takes_nodes_and_a_clicked_straight_segment_and_says_the_length() {
    use base_core::geom::Pt;
    let mut h = Host::default();
    h.scene.add(0, Kind::Rect { w: 30.0, h: 40.0 }, Xf::translate(10.0, 10.0));
    h.scene.add(0, Kind::Ellipse { w: 20.0, h: 20.0 }, Xf::translate(100.0, 10.0));
    h.ed.view.zoom = 2.0;
    h.ed.view.pan = egui::vec2(0.0, 0.0);
    let o = egui::Pos2::ZERO;
    // Near a corner of the rectangle the point is the corner itself; far from everything it is where the pointer is.
    assert_eq!(h.measure_point(o, h.w2s(o, Pt::new(11.0, 10.5))), Pt::new(10.0, 10.0));
    assert_eq!(h.measure_point(o, h.w2s(o, Pt::new(70.0, 70.0))), Pt::new(70.0, 70.0));
    // A click on the top edge gives that edge; on the round ellipse nothing straight.
    let edge = h.measure_pick(o, h.w2s(o, Pt::new(25.0, 10.5))).expect("the top edge");
    assert!(edge.segment && (edge.a.unwrap().dist(edge.b.unwrap()) - 30.0).abs() < 1e-9);
    let round = h.measure_pick(o, h.w2s(o, Pt::new(110.0, 10.0))).expect("the circle");
    assert!(matches!(round.picked, Some(super::Picked::Ellipse { .. })), "the circle by its radius");
    // The middle of the top edge is a point of the ruler too.
    assert_eq!(h.measure_point(o, h.w2s(o, Pt::new(25.5, 10.5))), Pt::new(25.0, 10.0));
    let text = super::measure_text(Pt::new(0.0, 0.0), Pt::new(30.0, -40.0), base_core::units::Units::Mm, base_core::units::Units::Mm);
    let both = super::measure_text(Pt::new(0.0, 0.0), Pt::new(25.4, 0.0), base_core::units::Units::Mm, base_core::units::Units::Inch);
    assert!(both.starts_with("25.40 mm [1.000 in]"), "the units of the machine beside: {both}");
    assert!(text.starts_with("50") && text.contains("ΔX 30") && text.contains("ΔY -40") && text.contains("α 53.1°"), "{text}");
    // The tool is in the palette with its key, and Escape forgets the measurement.
    assert!(Tool::ALL.iter().any(|(t, l, k)| *t == Tool::Measure && *l == "Ruler (M)" && *k == egui::Key::M));
    h.ed.measure = super::Measure { a: Some(Pt::new(0.0, 0.0)), ..Default::default() };
    assert_eq!(h.ed.measure.line(Some(Pt::new(3.0, 4.0))).map(|(a, b)| a.dist(b)), Some(5.0), "to the pointer while the end is not set");
}

#[test]
fn a_right_click_with_a_tool_goes_back_to_selecting_and_several_selected_objects_have_frames() {
    let (mut h, a, b) = host_with_two_rects();
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
        out.shapes
    };
    let at = egui::pos2(400.0, 300.0);
    for tool in [Tool::Rect, Tool::Pen, Tool::Node, Tool::Measure] {
        super::select_tool(&mut h.ed, tool);
        h.ed.sel = vec![a];
        frame(&mut h, vec![egui::Event::PointerMoved(at)]);
        let right = |down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed: down, modifiers: Default::default() };
        frame(&mut h, vec![right(true), right(false)]);
        assert_eq!(h.ed.tool, Tool::Select, "{tool:?}: back to the select tool");
        assert!(h.ed.sel.is_empty(), "{tool:?}: as a double Escape");
    }
    // Two selected objects: each has a dashed frame of its own besides the frame of the selection.
    h.ed.sel = vec![a, b];
    let shapes = frame(&mut h, vec![]);
    let dashes = shapes.iter().filter(|s| matches!(&s.shape, egui::Shape::LineSegment { .. })).count();
    h.ed.sel = vec![a];
    let single = frame(&mut h, vec![]).iter().filter(|s| matches!(&s.shape, egui::Shape::LineSegment { .. })).count();
    assert!(dashes > single + 8, "dashes around both objects: {dashes} against {single}");
}

#[test]
fn a_layer_that_is_not_made_is_faded_towards_the_work_area() {
    let c = super::faded_colour(egui::Color32::BLACK, egui::Color32::WHITE);
    assert!(c.r() > 150 && c.r() == c.g(), "{c:?}");
    assert_eq!(super::faded_colour(egui::Color32::WHITE, egui::Color32::WHITE), egui::Color32::WHITE);
}

#[test]
fn a_right_click_on_a_node_opens_the_menu_of_the_node_bar_and_elsewhere_goes_back_to_selecting() {
    use base_core::geom::Pt;
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Rect { w: 40.0, h: 30.0 }, Xf::translate(20.0, 20.0));
    h.ed.sel = vec![id];
    super::select_tool(&mut h.ed, Tool::Node);
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h, vec![]);
    frame(&mut h, vec![]);
    let right = |at: egui::Pos2, down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed: down, modifiers: Default::default() };
    // The first corner of the rectangle (a rectangle in the node tool is made a path of four corners).
    let corner = h.w2s(h.ed.canvas_origin, Pt::new(20.0, 20.0));
    frame(&mut h, vec![egui::Event::PointerMoved(corner)]);
    frame(&mut h, vec![right(corner, true), right(corner, false)]);
    frame(&mut h, vec![]);
    assert_eq!(h.ed.tool, Tool::Node, "the menu, not the select tool");
    assert!(h.ed.node_menu && h.ed.node_sel.len() == 1, "the node is taken and its menu is open");
    // A right click away from the shape closes the menu; the next one goes back to the select tool.
    let away = (corner + egui::vec2(260.0, 200.0)).min(egui::pos2(780.0, 580.0));
    for _ in 0..2 {
        frame(&mut h, vec![egui::Event::PointerMoved(away), right(away, true), right(away, false)]);
        frame(&mut h, vec![]);
    }
    assert_eq!(h.ed.tool, Tool::Select);
}

#[test]
fn shift_draws_a_circle_with_the_ellipse_tool_and_a_square_with_the_rectangle() {
    use base_core::geom::Pt;
    let start = Pt::new(10.0, 10.0);
    assert_eq!(super::keep_square(Tool::Ellipse, start, Pt::new(40.0, 20.0), true), Pt::new(40.0, 40.0));
    assert_eq!(super::keep_square(Tool::Rect, start, Pt::new(0.0, -20.0), true), Pt::new(-20.0, -20.0), "towards the pointer");
    assert_eq!(super::keep_square(Tool::Ellipse, start, Pt::new(40.0, 20.0), false), Pt::new(40.0, 20.0));
    assert_eq!(super::keep_square(Tool::Line, start, Pt::new(40.0, 20.0), true), Pt::new(40.0, 20.0), "a line is not squared");
}

#[test]
fn shift_draws_a_level_or_an_upright_line() {
    use base_core::geom::Pt;
    use base_core::scene::Kind;
    let start = Pt::new(10.0, 10.0);
    let straight = |x: f64, y: f64| super::keep_straight(start, Pt::new(x, y), Pt::new(x, y), true);
    assert_eq!(straight(40.0, 20.0), Pt::new(40.0, 10.0), "more to the right: level");
    assert_eq!(straight(-40.0, 20.0), Pt::new(-40.0, 10.0), "more to the left: level");
    assert_eq!(straight(14.0, -30.0), Pt::new(10.0, -30.0), "more up: upright");
    assert_eq!(super::keep_straight(start, Pt::new(40.0, 20.0), Pt::new(40.0, 20.0), false), Pt::new(40.0, 20.0), "as it is without Shift");
    // On a grid of 10 mm both ways are 10 mm long: the pointer decides.
    assert_eq!(super::keep_straight(start, Pt::new(16.0, 17.0), Pt::new(20.0, 20.0), true), Pt::new(10.0, 20.0));

    // The same on the work area, with the line and with the pen.
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let run = |h: &mut Host, modifiers: egui::Modifiers, mut events: Vec<egui::Event>| {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    let button = |pos: egui::Pos2, pressed: bool, modifiers: egui::Modifiers| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers };
    let last_path = |h: &Host| match &h.scene.shapes.last().unwrap().kind {
        Kind::Path(p) => p[0].pts.clone(),
        k => panic!("a path: {k:?}"),
    };
    let near = |a: Pt, b: Pt| a.dist(b) < 0.5;
    for (modifiers, level) in [(egui::Modifiers::SHIFT, true), (egui::Modifiers::NONE, false)] {
        let mut h = Host::default();
        h.ed.snap = false;
        super::select_tool(&mut h.ed, Tool::Line);
        run(&mut h, modifiers, vec![]);
        run(&mut h, modifiers, vec![]);
        let at = |h: &Host, x: f64, y: f64| h.w2s(h.ed.canvas_origin, Pt::new(x, y));
        let (a, b) = (at(&h, 20.0, 20.0), at(&h, 80.0, 35.0));
        run(&mut h, modifiers, vec![egui::Event::PointerMoved(a), button(a, true, modifiers)]);
        run(&mut h, modifiers, vec![egui::Event::PointerMoved(b)]);
        run(&mut h, modifiers, vec![button(b, false, modifiers)]);
        let p = last_path(&h);
        assert!(near(p[0], Pt::new(20.0, 20.0)) && near(p[1], Pt::new(80.0, if level { 20.0 } else { 35.0 })), "{p:?}");
        assert_eq!(p[0].y == p[1].y, level, "exactly level with Shift: {p:?}");

        super::select_tool(&mut h.ed, Tool::Pen);
        for (x, y) in [(20.0, 50.0), (80.0, 60.0), (90.0, 120.0)] {
            let m = at(&h, x, y);
            run(&mut h, modifiers, vec![egui::Event::PointerMoved(m), button(m, true, modifiers)]);
            run(&mut h, modifiers, vec![button(m, false, modifiers)]);
        }
        let p = h.ed.pen_pts.clone();
        assert_eq!(p.len(), 3, "{p:?}");
        assert_eq!(p[0].y == p[1].y && p[1].x == p[2].x, level, "level, then upright: {p:?}");
    }
}

/// A shape is taken hold of by its line: inside it the pointer is the ordinary one and a drag selects what lies there.
#[test]
fn a_drag_inside_a_shape_selects_and_a_drag_of_its_line_moves_it() {
    use base_core::geom::{Pt, Xf};
    use base_core::scene::Kind;
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let run = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
        out.platform_output.cursor_icon
    };
    let mut h = Host::default();
    h.scene.shapes.clear();
    h.ed.snap = false;
    let frame = h.scene.add(0, Kind::Rect { w: 100.0, h: 100.0 }, Xf::translate(10.0, 10.0));
    let small = h.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(50.0, 50.0));
    super::select_tool(&mut h.ed, Tool::Select);
    run(&mut h, vec![]);
    run(&mut h, vec![]);
    let drag = |h: &mut Host, a: (f64, f64), b: (f64, f64)| {
        let at = |h: &Host, p: (f64, f64)| h.w2s(h.ed.canvas_origin, Pt::new(p.0, p.1));
        let (a, b) = (at(h, a), at(h, b));
        let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        run(h, vec![egui::Event::PointerMoved(a)]);
        let icon = run(h, vec![]);
        run(h, vec![button(a, true)]);
        run(h, vec![egui::Event::PointerMoved(a + (b - a) / 2.0)]);
        run(h, vec![egui::Event::PointerMoved(b)]);
        run(h, vec![button(b, false)]);
        run(h, vec![]);
        icon
    };
    let place = |h: &Host, id: u64| h.scene.shape(id).unwrap().bounds().unwrap().min;
    // Inside the frame: both ways round only the small square is selected, and nothing moves.
    for (a, b) in [((30.0, 30.0), (90.0, 90.0)), ((60.0, 90.0), (30.0, 30.0))] {
        h.ed.sel.clear();
        assert_ne!(drag(&mut h, a, b), egui::CursorIcon::Move);
        assert_eq!(h.ed.sel, vec![small], "{a:?} to {b:?}");
    }
    // Inside a selected frame too.
    h.ed.sel = vec![frame];
    drag(&mut h, (30.0, 30.0), (40.0, 35.0));
    assert!(h.ed.sel.is_empty());
    assert!(place(&h, frame).dist(Pt::new(10.0, 10.0)) < 1e-9);
    // A rectangle over its line, from the right to the left, still takes the frame.
    drag(&mut h, (30.0, 30.0), (2.0, 25.0));
    assert_eq!(h.ed.sel, vec![frame]);
    // By the line it is moved; a click inside it selects it as before.
    h.ed.sel.clear();
    assert_eq!(drag(&mut h, (10.0, 30.0), (20.0, 30.0)), egui::CursorIcon::Move);
    assert_eq!(h.ed.sel, vec![frame]);
    assert!((place(&h, frame).x - 20.0).abs() < 0.5, "{:?}", place(&h, frame));
    let inside = Pt::new(35.0, 90.0);
    assert_eq!((h.hit_shape(inside), h.grab_shape(inside)), (Some(frame), None));
}

/// The style trace window of a picture: it opens from the menu, the lines come from the thread, the window keeps its size,
/// and Trace puts one path in the place of the picture on a layer without shapes.
#[test]
fn the_style_trace_window_makes_the_lines_and_puts_them_on_an_empty_layer() {
    use crate::editor::EditorStyleTrace;
    use crate::menu::StdAct;
    let mut h = Host::default();
    // A dark disc on white, 40 x 30 mm, put at (10, 20).
    let gray = (0..60 * 45).map(|i| { let (x, y) = ((i % 60) as f64, (i / 60) as f64); if (x - 30.0).hypot(y - 22.0) < 15.0 { 20 } else { 255 } }).collect();
    let im = base_core::image::ImageData { name: "disc.png".into(), px_w: 60, px_h: 45, gray, w: 40.0, h: 30.0, invert: false };
    h.scene.add(2, Kind::Rect { w: 5.0, h: 5.0 }, Xf::IDENTITY);
    let pic = h.scene.add(0, Kind::Image(im), Xf::translate(10.0, 20.0));
    h.ed.sel = vec![pic];
    assert!(StdAct::StyleTrace.enabled(&h));
    StdAct::StyleTrace.run(&mut h);
    let d = h.ed.style_dlg.as_ref().expect("the window opened");
    assert_eq!(d.layer, 1, "the first layer with no shapes, not the picture's (0) nor the one with the rectangle (2)");
    let ctx = egui::Context::default();
    let mut heights = vec![];
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1800.0, 1100.0));
    for _ in 0..400 {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| h.image_dialogs(&ui.ctx().clone()));
        out.textures_delta.clear();
        heights.push(ctx.memory(|m| m.area_rect(egui::Id::unique(Some("w_style_trace")))).map_or(0.0, |r| r.height()));
        if h.ed.style_dlg.as_ref().is_some_and(|d| d.ready().is_some()) && heights.len() > 40 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let n = heights.len();
    assert!(heights[n - 1] > 300.0 && heights[n - 1] < 1000.0 && heights[n - 1] == heights[5], "the window grew: {heights:?}");
    let d = h.ed.style_dlg.take().unwrap();
    let out = d.ready().cloned().expect("the result came from the thread");
    assert!(!out.lines.is_empty());
    h.apply_style_trace(&d, &out);
    let s = h.scene.shapes.last().unwrap();
    assert_eq!((s.layer, s.xf), (1, Xf::translate(10.0, 20.0)));
    assert!(matches!(&s.kind, Kind::Path(lines) if lines.len() == out.lines.len()));
    assert_eq!(h.ed.sel, vec![s.id]);
    assert_eq!(h.scene.shapes.len(), 3, "the picture is kept");
}

/// The style trace window in Polish, with the longest labels, keeps its size (runs in a process of its own: the language is
/// the same for the whole program).
#[test]
#[ignore = "run by the_style_trace_window_keeps_its_size_in_a_longer_language in a process of its own"]
fn style_trace_window_in_polish() {
    use crate::editor::EditorStyleTrace;
    if std::env::var_os("BASE_UI_ALONE").is_none() {
        return;
    }
    crate::i18n::set_lang(crate::i18n::Lang::Pl);
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "a.png".into(), px_w: 40, px_h: 30, gray: vec![90; 1200], w: 40.0, h: 30.0, invert: false };
    let pic = h.scene.add(0, Kind::Image(im), Xf::IDENTITY);
    h.ed.sel = vec![pic];
    h.open_style_trace();
    // The style with the most settings and the longest names.
    h.ed.style_dlg.as_mut().unwrap().params = base_core::style_trace::Style::FlowLines.defaults();
    let ctx = egui::Context::default();
    let w = window_widths(&ctx, 30, |ctx| h.image_dialogs(ctx));
    assert!(w[3] > 500.0 && w[3] < 1300.0 && w.windows(2).skip(3).all(|p| p[0] == p[1]), "{w:?}");
}

#[test]
fn the_style_trace_window_keeps_its_size_in_a_longer_language() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "editor::tests::style_trace_window_in_polish", "--ignored", "--nocapture"])
        .env("BASE_UI_ALONE", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string() + String::from_utf8_lossy(&out.stderr).as_ref();
    assert!(out.status.success() && text.contains("1 passed"), "{text}");
}

#[test]
fn selected_shapes_become_no_go_zones_and_leave_the_drawing() {
    use base_core::zones::ZoneShape;
    let mut h = Host { zones: Some(vec![]), ..Host::default() };
    let sq = h.scene.add(0, Kind::Rect { w: 20.0, h: 10.0 }, Xf::translate(5.0, 5.0));
    let round = h.scene.add(0, Kind::Ellipse { w: 16.0, h: 16.0 }, Xf::translate(60.0, 40.0));
    let kept = h.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(90.0, 5.0));
    let locked = h.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(90.0, 50.0));
    h.scene.shapes.iter_mut().find(|s| s.id == locked).unwrap().locked = true;
    h.ed.sel = vec![sq, round, locked];
    super::context_menu::add_as_zones(&mut h);
    let zones = h.zones.clone().unwrap();
    assert_eq!(zones.len(), 2, "the locked shape is not taken");
    let b = zones[0].shape.bounds();
    assert!((b.min.x - 5.0).abs() < 1e-6 && (b.max.x - 25.0).abs() < 1e-6 && (b.max.y - b.min.y - 10.0).abs() < 1e-6, "{zones:?}");
    assert!(matches!(zones[1].shape, ZoneShape::Circle { r, .. } if (r - 8.0).abs() < 0.1), "{zones:?}");
    assert!(zones.iter().all(|z| z.enabled && z.check().is_ok()));
    let left: Vec<u64> = h.scene.shapes.iter().map(|s| s.id).collect();
    assert_eq!(left, vec![kept, locked], "the shapes made into zones are gone, the others stay");
    assert!(!h.undo.is_empty(), "it can be undone");
    // Without zones in the program nothing is offered.
    assert!(!Host::default().can_add_zones());
}

#[test]
fn the_layer_of_the_properties_moves_the_unlocked_selection_and_becomes_the_active_one() {
    let mut h = Host::default();
    let a = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::IDENTITY);
    let b = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0, 0.0));
    h.scene.shape_mut(b).unwrap().locked = true;
    h.ed.sel = vec![a, b];
    super::set_layer(&mut h, 7);
    assert_eq!(h.scene.shape(a).unwrap().layer, 7);
    assert_eq!(h.scene.shape(b).unwrap().layer, 0, "a locked shape stays");
    assert_eq!(h.ed.active_layer, 7);
    assert!(!h.undo.is_empty(), "it can be undone");
}

/// A ghost of the other side of a two-sided job is picked with a click (its id never goes into the selection of shapes, though the
/// other side counts its ids the same way), dragging it moves nothing, and the selected shapes align to it.
#[test]
fn a_ghost_is_selected_by_a_click_never_moves_and_is_what_the_selection_aligns_to() {
    use base_core::geom::Pt;
    use super::commands::EditorCommands;
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(10.0, 10.0));
    // The ghost has the same id as the shape of this side.
    let mut other = Scene::default();
    let gid = other.add(0, Kind::Rect { w: 30.0, h: 20.0 }, Xf::translate(100.0, 50.0));
    assert_eq!(gid, id);
    h.ghosts = other.shapes.clone();
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h, vec![]);
    frame(&mut h, vec![]);
    let button = |at: egui::Pos2, down: bool, _: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
    let on_ghost = h.w2s(h.ed.canvas_origin, Pt::new(100.0, 60.0));
    frame(&mut h, vec![egui::Event::PointerMoved(on_ghost), button(on_ghost, true, false), button(on_ghost, false, false)]);
    frame(&mut h, vec![]);
    assert!(h.ed.sel.is_empty() && h.ed.ghost_sel == vec![gid], "the ghost, not the shape with its id: {:?} {:?}", h.ed.sel, h.ed.ghost_sel);
    // A drag from the ghost moves nothing.
    let to = on_ghost + egui::vec2(80.0, 40.0);
    frame(&mut h, vec![egui::Event::PointerMoved(on_ghost), button(on_ghost, true, false)]);
    for k in 1..=5 {
        frame(&mut h, vec![egui::Event::PointerMoved(on_ghost + (to - on_ghost) * (k as f32 / 5.0))]);
    }
    frame(&mut h, vec![button(to, false, false)]);
    frame(&mut h, vec![]);
    assert_eq!(h.ghosts[0].bounds(), other.shapes[0].bounds(), "a ghost stays where it is");
    assert_eq!(h.scene.shape(id).unwrap().bounds().unwrap().min, Pt::new(10.0, 10.0), "and so does the shape");
    // The shape is added to the selection (as Shift+click does); the ghost stays the reference.
    h.ed.sel = vec![id];
    h.align(0);
    assert_eq!(h.scene.shape(id).unwrap().bounds().unwrap().min.x, 100.0, "left edges together, on the ghost");
    h.align(5);
    assert_eq!(h.scene.shape(id).unwrap().bounds().unwrap().max.y, 70.0, "bottom edges together");
    // A click on an empty place lets the ghost go.
    let empty = h.w2s(h.ed.canvas_origin, Pt::new(180.0, 5.0));
    frame(&mut h, vec![egui::Event::PointerMoved(empty), button(empty, true, false), button(empty, false, false)]);
    frame(&mut h, vec![]);
    assert!(h.ed.sel.is_empty() && h.ed.ghost_sel.is_empty());
}

#[test]
fn a_drag_with_the_right_button_moves_the_view_also_beside_the_work_area_and_opens_no_menu() {
    let mut h = Host::default();
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h, vec![]);
    frame(&mut h, vec![]);
    let right = |at: egui::Pos2, down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed: down, modifiers: Default::default() };
    // In a corner of the canvas, away from the work area (and on it): the view follows the pointer.
    for start in [egui::pos2(790.0, 590.0), egui::pos2(400.0, 300.0)] {
        h.ed.view.auto_fit = false;
        let before = h.ed.view.pan;
        frame(&mut h, vec![egui::Event::PointerMoved(start), right(start, true)]);
        let mut at = start;
        for _ in 0..5 {
            at -= egui::vec2(20.0, 10.0);
            frame(&mut h, vec![egui::Event::PointerMoved(at)]);
        }
        frame(&mut h, vec![right(at, false)]);
        frame(&mut h, vec![]);
        let moved = h.ed.view.pan - before;
        assert!((moved - (at - start)).length() < 25.0 && moved.length() > 70.0, "{start:?}: moved {moved:?}, pointer {:?}", at - start);
        assert_eq!(h.ed.tool, Tool::Select);
        assert!(!egui::Popup::is_any_open(&ctx), "no menu after a drag");
    }
}

/// A picture changed in place (Adjust image, undo) gets a new texture: the canvas showed the old one before, while the project had
/// the new pixels.
#[test]
fn a_picture_changed_in_place_gets_a_new_texture() {
    let mut h = Host::default();
    let im = base_core::image::ImageData { name: "p".into(), px_w: 4, px_h: 4, gray: vec![20; 16], w: 10.0, h: 10.0, invert: false };
    let id = h.scene.add(0, Kind::Image(im.clone()), Xf::translate(10.0, 10.0));
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let frame = |h: &mut Host| {
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h);
    let key_now = |h: &Host| match &h.scene.shapes.iter().find(|s| s.id == id).unwrap().kind {
        Kind::Image(i) => super::image_tex_key(id, i),
        _ => unreachable!(),
    };
    let old = key_now(&h);
    assert!(h.ed.image_tex.contains_key(&old));
    // The same shape, lighter pixels (as Apply of Adjust image puts them).
    let light = im.adjusted(&base_core::image::Adjust { brightness: 0.6, ..Default::default() });
    if let Some(s) = h.scene.shapes.iter_mut().find(|s| s.id == id) {
        s.kind = Kind::Image(light.clone());
    }
    frame(&mut h);
    assert!(!h.ed.image_tex.contains_key(&old), "the old texture is dropped");
    assert!(h.ed.image_tex.contains_key(&key_now(&h)), "the new pixels have a texture");
    assert_eq!(h.ed.image_tex.len(), 1);
}

/// The grid goes through the zero of the machine: on a work area 100 mm high with its zero at the front left (the default), a grid
/// of 30 mm has its lines 10, 40, 70 and 100 mm from the top.
#[test]
fn the_grid_snaps_through_the_zero_of_the_machine() {
    use base_core::geom::Pt;
    let mut h = Host::default();
    h.ed.grid = 30.0;
    h.ed.snap = true;
    assert_eq!(h.work_axes(), WorkAxes::front_left(100.0));
    assert_eq!(h.snapped(Pt::new(31.0, 9.0)), Pt::new(30.0, 10.0));
    assert_eq!(h.snapped(Pt::new(59.0, 98.0)), Pt::new(60.0, 100.0));
    // In the numbers of the machine the point is on whole steps of the grid.
    assert_eq!(h.work_axes().shown(h.snapped(Pt::new(31.0, 9.0))), Pt::new(30.0, 90.0));
}

/// With the secondary grid switched on, points and moved objects snap to its lines too, and still to those of the main grid.
#[test]
fn snapping_takes_the_lines_of_the_secondary_grid_when_it_is_on() {
    use base_core::geom::Pt;
    let mut h = Host::default();
    (h.ed.grid, h.ed.snap) = (10.0, true);
    h.ed.grid_prefs.minor_mm = 2.0;
    let near = |a: Pt, x: f64, y: f64| assert!(a.dist(Pt::new(x, y)) < 1e-9, "{a:?}, not {x}, {y}");
    near(h.snapped(Pt::new(13.2, 26.7)), 10.0, 30.0);
    h.ed.grid_prefs.minor_on = true;
    near(h.snapped(Pt::new(13.2, 26.7)), 14.0, 26.0);
    // 3 mm does not divide 10 mm: the lines of both grids count.
    h.ed.grid_prefs.minor_mm = 3.0;
    assert_eq!([9.8, 11.4, 6.2].map(|v| h.ed.to_grid(v)), [10.0, 12.0, 6.0]);

    // An object dragged with the mouse moves by steps of the secondary grid; without it by steps of the main one.
    for (on, moved) in [(true, 14.0), (false, 10.0)] {
        let mut h = Host::default();
        (h.ed.grid, h.ed.snap, h.ed.snap_objects) = (10.0, true, false);
        (h.ed.grid_prefs.minor_mm, h.ed.grid_prefs.minor_on) = (2.0, on);
        let id = h.scene.add(0, Kind::Rect { w: 40.0, h: 40.0 }, Xf::translate(10.0, 10.0));
        h.ed.sel = vec![id];
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let frame = |h: &mut Host, events: Vec<egui::Event>| {
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
            });
            out.textures_delta.clear();
        };
        for _ in 0..3 {
            frame(&mut h, vec![]);
        }
        let at = |h: &Host, x: f64| h.w2s(h.ed.canvas_origin, Pt::new(x, 30.0));
        let button = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let (from, to) = (at(&h, 10.0), at(&h, 23.4));
        frame(&mut h, vec![egui::Event::PointerMoved(from)]);
        frame(&mut h, vec![button(from, true)]);
        for k in 1..=4 {
            frame(&mut h, vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 4.0))]);
        }
        frame(&mut h, vec![button(to, false)]);
        let x = h.scene.bounds_of(&[id]).unwrap().min.x;
        assert!((x - 10.0 - moved).abs() < 1e-6, "secondary grid {on}: moved by {}", x - 10.0);
    }
}

/// A click on the line of the selected object swaps its handles between resizing and turning / slanting, as a click on a handle
/// does; a click on another object selects it.
#[test]
fn a_click_on_the_line_of_the_selected_object_swaps_its_handles() {
    use base_core::geom::Pt;
    let mut h = Host::default();
    let id = h.scene.add(0, Kind::Rect { w: 40.0, h: 40.0 }, Xf::translate(10.0, 10.0));
    let other = h.scene.add(0, Kind::Rect { w: 20.0, h: 20.0 }, Xf::translate(100.0, 10.0));
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let mut time = 0.0;
    let mut frame = |h: &mut Host, events: Vec<egui::Event>| {
        // Seconds apart: two clicks are not a double click (which opens the node tool).
        time += 1.0;
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, time: Some(time), ..Default::default() }, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    frame(&mut h, vec![]);
    frame(&mut h, vec![]);
    let button = |at: egui::Pos2, down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
    let mut click = |h: &mut Host, w: Pt| {
        let at = h.w2s(h.ed.canvas_origin, w);
        frame(h, vec![egui::Event::PointerMoved(at), button(at, true), button(at, false)]);
        frame(h, vec![]);
    };
    // The left line, halfway up.
    let line = Pt::new(10.0, 30.0);
    click(&mut h, line);
    assert!(h.ed.sel == vec![id] && !h.ed.rotate_mode, "the first click selects: {:?}", h.ed.sel);
    click(&mut h, line);
    assert!(h.ed.rotate_mode, "the next click on the line turns and slants");
    click(&mut h, line);
    assert!(!h.ed.rotate_mode, "and the one after it resizes again");
    click(&mut h, Pt::new(100.0, 20.0));
    assert_eq!(h.ed.sel, vec![other], "a click on another object selects it");
}

#[test]
fn a_rectangle_becomes_a_nesting_area_and_the_selection_is_nested_into_it() {
    use crate::menu::StdAct;
    let mut h = Host::default();
    // A 100 x 40 rectangle turned by a quarter about (200, 0) (it stands 40 wide and 100 high), and parts far away: six 15 x 15 squares,
    // which fit two by three, and a 120 x 10 bar, which never does.
    let area = h.scene.add(0, Kind::Rect { w: 100.0, h: 40.0 }, Xf::rotate_about(std::f64::consts::FRAC_PI_2, base_core::geom::Pt::new(200.0, 0.0)));
    let squares: Vec<u64> = (0..6).map(|i| h.scene.add(1, Kind::Rect { w: 15.0, h: 15.0 }, Xf::translate(400.0 + i as f64 * 20.0, 300.0))).collect();
    let bar = h.scene.add(1, Kind::Rect { w: 120.0, h: 10.0 }, Xf::translate(400.0, 400.0));
    // Nothing to nest into yet.
    h.ed.sel = squares.clone();
    assert!(!StdAct::NestIntoArea.enabled(&h));
    nest_area::nest_into_area(&mut h);
    assert_eq!(h.said(), crate::i18n::tr("Make a rectangle a nesting area first: right click on it."));
    // The switch takes rectangles only; it makes the area and turns it back.
    h.ed.sel = vec![area, squares[0]];
    assert!(StdAct::ToggleNestArea.enabled(&h), "two rectangles");
    h.ed.sel = vec![area];
    assert_eq!(nest_area::switch_label(&h), "Make nesting area");
    StdAct::ToggleNestArea.run(&mut h);
    assert!(h.scene.shape(area).unwrap().nest_area);
    assert_eq!(nest_area::switch_label(&h), "Back to a rectangle");
    assert_eq!(StdAct::ToggleNestArea.checked(&h), Some(true));
    // The area is drawn (dashed, with its name) without trouble.
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
    });
    out.textures_delta.clear();
    // Nest: the squares go in, the bar stays where it was and stays selected; one step of undo.
    let undo_before = h.undo.len();
    let mut sel = squares.clone();
    sel.push(bar);
    h.ed.sel = sel;
    assert!(StdAct::NestIntoArea.enabled(&h));
    StdAct::NestIntoArea.run(&mut h);
    assert_eq!(h.undo.len(), undo_before + 1);
    assert_eq!(h.ed.sel, vec![bar], "{}", h.said());
    assert_eq!(h.scene.shape(bar).unwrap().xf, Xf::translate(400.0, 400.0));
    // Inside the area (turned by a quarter, so its box is the area itself: 40 wide, 100 high).
    let a = h.scene.shape(area).unwrap().bounds().unwrap();
    assert!(((a.max.x - a.min.x) - 40.0).abs() < 1e-6 && ((a.max.y - a.min.y) - 100.0).abs() < 1e-6, "{a:?}");
    for id in &squares {
        let b = h.scene.shape(*id).unwrap().bounds().unwrap();
        assert!(b.min.x >= a.min.x - 1e-6 && b.max.x <= a.max.x + 1e-6 && b.min.y >= a.min.y - 1e-6 && b.max.y <= a.max.y + 1e-6, "{id}: {b:?} in {a:?}");
    }
    for (i, a) in squares.iter().enumerate() {
        for b in &squares[i + 1..] {
            let (p, q) = (h.scene.shape(*a).unwrap().bounds().unwrap(), h.scene.shape(*b).unwrap().bounds().unwrap());
            assert!(p.max.x <= q.min.x + 1e-6 || q.max.x <= p.min.x + 1e-6 || p.max.y <= q.min.y + 1e-6 || q.max.y <= p.min.y + 1e-6, "{a} and {b} overlap");
        }
    }
    assert!(!h.scene.shape(area).unwrap().nest_area || h.scene.shape(area).unwrap().xf == Xf::rotate_about(std::f64::consts::FRAC_PI_2, base_core::geom::Pt::new(200.0, 0.0)), "the area itself does not move");
    // Nesting again keeps clear of what is in the area now: nothing more fits.
    h.ed.sel = vec![bar];
    nest_area::nest_into_area(&mut h);
    assert_eq!(h.said(), crate::i18n::tr("Nothing fits in the nesting area."));
    // A click inside the area does not pick it (only its outline does), so a drag there selects what lies in it.
    let inside = base_core::geom::Pt::new(a.min.x + 2.0, a.max.y - 2.0);
    assert_ne!(h.hit_shape(inside), Some(area));
    let edge = base_core::geom::Pt::new(a.min.x, (a.min.y + a.max.y) / 2.0);
    assert_eq!(h.hit_shape(edge), Some(area));
    // Commands that change the kind of a shape leave the area a rectangle (else it could not be filled or switched back).
    let undo_before = h.undo.len();
    for act in [StdAct::ToCurves, StdAct::ToPath, StdAct::EditNodes] {
        h.ed.sel = vec![area];
        act.run(&mut h);
        h.ed.tool = Tool::Select;
        assert!(matches!(h.scene.shape(area).unwrap().kind, Kind::Rect { .. }), "{act:?}");
    }
    h.ed.sel = vec![area, squares[0]];
    StdAct::BoolUnion.run(&mut h);
    h.offset_selected(2.0, false);
    h.round_corners(2.0);
    let s = h.scene.shape(area).expect("still there");
    assert!(s.nest_area && matches!(s.kind, Kind::Rect { w, h } if w == 100.0 && h == 40.0));
    let _ = undo_before;
    // Design commands leave the area alone; turning it back makes a plain rectangle.
    h.ed.sel = vec![area];
    assert!(h.design_ids().is_empty());
    StdAct::ToggleNestArea.run(&mut h);
    assert!(!h.scene.shape(area).unwrap().nest_area);
}

#[test]
fn with_several_nesting_areas_a_window_asks_which_one_by_its_number() {
    use crate::menu::StdAct;
    let mut h = Host::default();
    // Two areas, numbered in the order they were made (also when the second one is moved to the back), and three squares.
    let one = h.scene.add(0, Kind::Rect { w: 60.0, h: 60.0 }, Xf::translate(0.0, 0.0));
    let two = h.scene.add(0, Kind::Rect { w: 60.0, h: 60.0 }, Xf::translate(200.0, 0.0));
    for id in [one, two] {
        h.scene.shape_mut(id).unwrap().nest_area = true;
    }
    let two_shape = h.scene.shapes.remove(1);
    h.scene.shapes.insert(0, two_shape);
    assert_eq!((nest_area::number(&h.scene, one), nest_area::number(&h.scene, two)), (Some(1), Some(2)));
    let squares: Vec<u64> = (0..3).map(|i| h.scene.add(1, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(400.0 + i as f64 * 20.0, 300.0))).collect();
    let before: Vec<Xf> = squares.iter().map(|id| h.scene.shape(*id).unwrap().xf).collect();
    // Without an area among the selection the button asks; nothing moves yet.
    h.ed.sel = squares.clone();
    StdAct::NestIntoArea.run(&mut h);
    assert!(h.ed.nest_pick);
    assert_eq!(squares.iter().map(|id| h.scene.shape(*id).unwrap().xf).collect::<Vec<_>>(), before);
    // The window: a button for each area; the one under the mouse is drawn stronger; a click on "Nesting area 2" fills that one.
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0));
    let mut t = 0.0;
    let mut frame = |h: &mut Host, events: Vec<egui::Event>| {
        t += 0.05;
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), time: Some(t), events, ..Default::default() }, |ui| h.image_dialogs(&ui.ctx().clone()));
        out.textures_delta.clear();
    };
    for _ in 0..3 {
        frame(&mut h, vec![]);
    }
    let mut buttons: Vec<egui::Rect> = ctx.viewport(|v| v.prev_pass.widgets.layers().filter(|(l, _)| l.order != egui::Order::Background).flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click()).map(|w| w.rect)).filter(|r| (r.height() - 26.0).abs() < 1.0 && r.width() > 150.0).collect());
    buttons.sort_by(|a, b| a.top().total_cmp(&b.top()));
    assert_eq!(buttons.len(), 2, "{buttons:?}");
    let at = buttons[1].center();
    frame(&mut h, vec![egui::Event::PointerMoved(at)]);
    frame(&mut h, vec![egui::Event::PointerMoved(at)]);
    assert_eq!(h.ed.nest_hover, Some(two));
    let press = |down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
    frame(&mut h, vec![press(true), press(false)]);
    assert!(!h.ed.nest_pick && h.ed.nest_hover.is_none());
    for id in &squares {
        let b = h.scene.shape(*id).unwrap().bounds().unwrap();
        assert!(b.min.x >= 200.0 - 1e-6 && b.max.x <= 260.0 + 1e-6 && b.min.y >= -1e-6 && b.max.y <= 60.0 + 1e-6, "{id}: {b:?} in area 2");
    }
    // An area selected together with the shapes is filled without asking; Cancel closes the window and moves nothing.
    let more = h.scene.add(1, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(500.0, 500.0));
    h.ed.sel = vec![one, more];
    StdAct::NestIntoArea.run(&mut h);
    assert!(!h.ed.nest_pick);
    assert!(h.scene.shape(more).unwrap().bounds().unwrap().max.x <= 60.0 + 1e-6);
    let last = h.scene.add(1, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(500.0, 500.0));
    h.ed.sel = vec![last];
    StdAct::NestIntoArea.run(&mut h);
    assert!(h.ed.nest_pick);
    h.ed.nest_pick = false;
    frame(&mut h, vec![]);
    assert_eq!(h.scene.shape(last).unwrap().xf, Xf::translate(500.0, 500.0));
}

/// Groups of groups are taken apart one step at a time, the last made first; a part picked in the tree is worked on alone.
#[test]
fn groups_lie_in_groups_and_come_apart_one_step_at_a_time() {
    let mut h = Host::default();
    let v: Vec<u64> = (0..5).map(|i| h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0 * i as f64, 0.0))).collect();
    h.ed.sel = v[0..2].to_vec();
    h.group_selection();
    h.ed.sel = v[2..4].to_vec();
    h.group_selection();
    let (g1, g2) = (h.scene.shape(v[0]).unwrap().group, h.scene.shape(v[2]).unwrap().group);
    h.ed.sel = v[0..4].to_vec();
    h.group_selection();
    assert_eq!(h.scene.group_of(v[0]), v[0..4]);
    // The same again changes nothing and leaves nothing to undo.
    let undo = h.undo.len();
    h.group_selection();
    assert_eq!(h.undo.len(), undo);
    h.duplicate();
    assert_eq!(h.scene.shapes.len(), 9);
    h.ungroup_selection();
    let (c1, c2) = (h.scene.shape(h.ed.sel[0]).unwrap().group, h.scene.shape(h.ed.sel[2]).unwrap().group);
    assert!(c1.is_some() && c2.is_some() && c1 != c2 && c1 != g1 && c2 != g2, "the copy has groups of its own inside");
    h.delete_selection();
    h.ed.sel = v[0..4].to_vec();
    h.ungroup_selection();
    assert_eq!((h.scene.shape(v[1]).unwrap().group, h.scene.shape(v[3]).unwrap().group), (g1, g2), "back to the two groups");
    // Both groups on each other: each moves as one.
    h.center_on_each_other();
    let at = |h: &Host, id: u64| h.scene.shape(id).unwrap().bounds().unwrap().min.x;
    assert!((at(&h, v[1]) - at(&h, v[0]) - 20.0).abs() < 1e-9);
    assert!((at(&h, v[2]) - at(&h, v[0])).abs() < 1e-9);
}

#[test]
fn no_more_than_thirty_groups_lie_one_in_another() {
    let mut h = Host::default();
    let v: Vec<u64> = (0..32).map(|i| h.scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(20.0 * i as f64, 0.0))).collect();
    for k in 2..=31 {
        h.ed.sel = v[..k].to_vec();
        h.group_selection();
    }
    let (undo, before) = (h.undo.len(), h.scene.shapes.clone());
    h.ed.sel = v.clone();
    h.group_selection();
    assert_eq!(h.scene.shapes, before);
    assert_eq!(h.undo.len(), undo);
    assert!(h.status.contains("30"), "{}", h.status);
}

/// The tab of the groups comes forward when a group is selected or made, and gives way to the tab that was there before when none
/// is selected any more.
#[test]
fn the_tab_of_the_groups_comes_forward_with_a_group() {
    use group_tree::{follow, group_selected, TAB_ID};
    let (mut h, a, b) = host_with_two_rects();
    h.ed.sel = vec![a];
    assert!(!group_selected(&h));
    assert_eq!(follow(&mut h, "layers"), None);
    h.ed.sel = vec![a, b];
    assert_eq!(follow(&mut h, "layers"), None, "no group yet");
    h.group_selection();
    assert!(group_selected(&h));
    assert_eq!(follow(&mut h, "layers"), Some(TAB_ID), "a group was made");
    assert_eq!(follow(&mut h, TAB_ID), None);
    assert_eq!(follow(&mut h, "device"), None, "another tab was chosen: it stays");
    assert_eq!(follow(&mut h, "device"), None);
    h.ed.sel.clear();
    assert_eq!(follow(&mut h, "device"), None);
    h.ed.sel = vec![a, b];
    assert_eq!(follow(&mut h, "layers"), Some(TAB_ID), "selected again");
    h.ed.sel = vec![b];
    assert_eq!(follow(&mut h, TAB_ID), None, "a part of the same group, picked in the tree");
    h.ed.sel.clear();
    assert_eq!(follow(&mut h, TAB_ID), Some("layers"), "back to the tab from before");
    // A group of groups is another group.
    let c = h.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(50.0, 0.0));
    h.ed.sel = vec![a, b];
    assert_eq!(follow(&mut h, "layers"), Some(TAB_ID));
    h.ed.sel = vec![a, b, c];
    h.group_selection();
    assert_eq!(follow(&mut h, "properties"), Some(TAB_ID));
    h.ed.locked = true;
    assert!(!group_selected(&h));
    assert_eq!(follow(&mut h, TAB_ID), Some("properties"));
}

/// A text alone is bent as a text; several shapes are bent as one piece into curves and keep their groups and layers.
#[test]
fn the_selection_is_bent_into_an_arc() {
    use bend_ui::{can_bend, open, window};
    let (mut h, a, b) = host_with_two_rects();
    assert!(!can_bend(&h), "nothing selected");
    let t = h.scene.add(2, Kind::Text(base_core::text::TextData { text: "Wesołych Świąt".into(), ..Default::default() }), Xf::translate(0.0, 50.0));
    let ctx = egui::Context::default();
    let draw = |h: &mut Host, events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| window(h, ui.ctx()));
        out.textures_delta.clear();
    };
    h.ed.sel = vec![t];
    open(&mut h);
    assert_eq!(h.ed.bend.as_ref().unwrap().arcs.up, 60.0);
    draw(&mut h, vec![]);
    h.ed.bend.as_mut().unwrap().arcs.up = -45.0;
    draw(&mut h, vec![]);
    let seen = bend_ui::preview(&h);
    assert!(matches!(&seen[&t].kind, Kind::Text(d) if d.bend == -45.0), "still a text");
    assert!(matches!(&h.scene.shape(t).unwrap().kind, Kind::Text(d) if d.bend == 0.0), "only shown");
    // Two grouped shapes: the window starts again for them.
    h.ed.sel = vec![a, b];
    h.group_selection();
    draw(&mut h, vec![]);
    assert_eq!(h.ed.bend.as_ref().unwrap().arcs.up, 60.0);
    let seen = bend_ui::preview(&h);
    let (sa, sb) = (&seen[&a], &seen[&b]);
    assert!(matches!(sa.kind, Kind::Bezier(_)) && sa.group.is_some() && sa.group == sb.group);
    // The two lean away from each other, evenly.
    let (ba, bb) = (sa.bounds().unwrap(), sb.bounds().unwrap());
    assert!((ba.max.y - bb.max.y).abs() < 0.01 && ba.max.y > 10.5, "{ba:?} {bb:?}");
    assert!(((ba.min.x + bb.max.x) / 2.0 - 15.0).abs() < 0.01);
    h.scene.shape_mut(a).unwrap().locked = true;
    h.scene.shape_mut(b).unwrap().locked = true;
    assert!(!can_bend(&h));
    draw(&mut h, vec![]);
    assert!(h.ed.bend.is_none(), "closed when nothing can be bent");
}

/// The handle under the selection: dragged up it bends a text, a shape, a group or a picture into an arch, shown on the way and made in
/// one step when it is let go; taken again it goes on from there, and a double click makes everything what it was.
#[test]
fn the_handle_under_the_selection_bends_anything() {
    use super::canvas::EditorCanvas;
    for what in 0..4 {
        let (mut h, a, b) = host_with_two_rects();
        h.ed.view.auto_fit = false;
        h.ed.view.need_fit = false;
        h.ed.view.zoom = 4.0;
        h.ed.view.pan = egui::vec2(200.0, 200.0);
        h.ed.sel = match what {
            0 => vec![a],
            1 => vec![a, b],
            2 => vec![h.scene.add(2, Kind::Text(base_core::text::TextData { text: "Text".into(), ..Default::default() }), Xf::translate(0.0, 50.0))],
            _ => vec![h.scene.add(1, Kind::Image(base_core::image::ImageData { name: "i".into(), px_w: 40, px_h: 10, gray: vec![0; 400], w: 40.0, h: 10.0, invert: false }), Xf::translate(0.0, 50.0))],
        };
        if what == 1 {
            h.group_selection();
        }
        let ctx = egui::Context::default();
        let time = std::cell::Cell::new(0.0);
        let frame = |h: &mut Host, events: Vec<egui::Event>| {
            time.set(time.get() + 0.05);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), time: Some(time.get()), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| h.canvas(ui));
            });
            out.textures_delta.clear();
        };
        let key = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let angle = |h: &Host| {
            let parts: Vec<&base_core::scene::Shape> = h.scene.shapes.iter().filter(|s| h.ed.sel.contains(&s.id)).collect();
            base_core::bend::known_frame(&parts).map_or(0.0, |f| f.arcs.up)
        };
        frame(&mut h, vec![]);
        let before = h.scene.shapes.clone();
        let pull = |h: &mut Host, by: f32| {
            let at = bend_ui::handle_at(h, h.ed.canvas_origin).expect("the handle");
            frame(h, vec![egui::Event::PointerMoved(at)]);
            frame(h, vec![key(at, true)]);
            for i in 1..=5 {
                frame(h, vec![egui::Event::PointerMoved(at + egui::vec2(0.0, by * i as f32 / 5.0))]);
            }
            let shown = bend_ui::preview(h);
            assert!(shown.len() == h.ed.sel.len() && h.ed.arc_live.is_some(), "{what}: shown while it is held");
            let end = at + egui::vec2(0.0, by);
            frame(h, vec![key(end, false)]);
            frame(h, vec![]);
            assert!(h.ed.arc_live.is_none() && h.ed.drag.is_none());
        };
        // Escape while it is held: nothing is bent, and letting go later changes nothing.
        let at = bend_ui::handle_at(&h, h.ed.canvas_origin).unwrap();
        frame(&mut h, vec![egui::Event::PointerMoved(at)]);
        frame(&mut h, vec![key(at, true)]);
        frame(&mut h, vec![egui::Event::PointerMoved(at - egui::vec2(0.0, 40.0))]);
        assert!(h.ed.arc_live.as_ref().is_some_and(|l| l.arcs.up > 0.0));
        let escape = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let mut out = ctx.run_ui(egui::RawInput { events: vec![escape], ..Default::default() }, |ui| super::keys::plain_keys(&mut h, ui.ctx(), true));
        out.textures_delta.clear();
        frame(&mut h, vec![]);
        frame(&mut h, vec![key(at - egui::vec2(0.0, 40.0), false)]);
        assert!(h.ed.arc_live.is_none() && h.scene.shapes == before && !h.ed.sel.is_empty(), "{what}: Escape");
        pull(&mut h, -50.0);
        let first = angle(&h);
        assert!(first > 30.0, "{what}: up is an arch, {first}");
        assert!(h.scene.shapes.iter().zip(&before).filter(|(s, _)| h.ed.sel.contains(&s.id)).all(|(s, b)| s != b && s.group == b.group && s.layer == b.layer));
        pull(&mut h, 90.0);
        assert!(angle(&h) < -10.0 && angle(&h) < first, "{what}: it goes on from where it was, to a smile: {}", angle(&h));
        // Two presses on the handle: straight again, the very shapes of before.
        let at = bend_ui::handle_at(&h, h.ed.canvas_origin).unwrap();
        for down in [true, false, true, false] {
            frame(&mut h, vec![egui::Event::PointerMoved(at), key(at, down)]);
        }
        frame(&mut h, vec![]);
        assert!(h.scene.shapes.iter().zip(&before).all(|(s, b)| s.kind == b.kind && s.bent.is_none()), "{what}");
        assert!(h.ed.tool == Tool::Select && !h.ed.sel.is_empty() && !h.ed.rotate_mode);
        // A locked shape has no handle.
        for id in h.ed.sel.clone() {
            h.scene.shape_mut(id).unwrap().locked = true;
        }
        assert!(bend_ui::handle_at(&h, h.ed.canvas_origin).is_none());
    }
}

/// The handle at the right of the selection bends it left–right, beside the arc up–down: each handle changes its own arc. The handles of a turned text
/// turn with it, so each is dragged the way it points.
#[test]
fn each_handle_has_an_arc_of_its_own_and_they_turn_with_a_text() {
    use super::canvas::EditorCanvas;
    let (mut h, a, _) = host_with_two_rects();
    h.ed.view.auto_fit = false;
    h.ed.view.need_fit = false;
    h.ed.view.zoom = 4.0;
    h.ed.view.pan = egui::vec2(200.0, 200.0);
    h.ed.sel = vec![a];
    let ctx = egui::Context::default();
    let time = std::cell::Cell::new(0.0);
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        time.set(time.get() + 0.05);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), time: Some(time.get()), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    let key = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(&mut h, vec![]);
    let o = h.ed.canvas_origin;
    let box_on_screen = |h: &Host| {
        let b = h.sel_bounds().unwrap();
        egui::Rect::from_two_pos(h.w2s(o, b.min), h.w2s(o, b.max))
    };
    let r = box_on_screen(&h);
    let hs = bend_ui::handles(&h, o);
    let (under, right) = (hs.at[0].unwrap(), hs.at[1].unwrap());
    assert!(under.y > r.max.y && (under.x - r.center().x).abs() < 0.5, "{under:?} {r:?}");
    assert!(right.x > r.max.x && (right.y - r.center().y).abs() < 0.5, "{right:?} {r:?}");
    assert_eq!(bend_ui::hit(&hs, right), Some(true));
    assert_eq!(bend_ui::hit(&hs, under), Some(false));
    let arcs = |h: &Host| base_core::bend::known_frame(&[h.scene.shape(a).unwrap()]).map_or((0.0, 0.0), |f| (f.arcs.up, f.arcs.side));
    let pull = |h: &mut Host, side: bool, by: egui::Vec2| {
        let at = bend_ui::handles(h, o).at[side as usize].expect("the handle");
        frame(h, vec![egui::Event::PointerMoved(at)]);
        frame(h, vec![key(at, true)]);
        for i in 1..=5 {
            frame(h, vec![egui::Event::PointerMoved(at + by * (i as f32 / 5.0))]);
        }
        frame(h, vec![key(at + by, false)]);
        frame(h, vec![]);
    };
    // Out to the right: the middle goes that way, so the ends go to the left.
    pull(&mut h, true, egui::vec2(60.0, 0.0));
    let (up, side) = arcs(&h);
    assert!(up == 0.0 && side > 10.0, "{up} {side}");
    let b = h.scene.shape(a).unwrap().bounds().unwrap();
    assert!(b.min.x < -0.1 && (b.max.x - 10.0).abs() < 1e-3, "{b:?}");
    // Up–down as well: the first arc stays as it is.
    pull(&mut h, false, egui::vec2(0.0, -60.0));
    let (up, both) = arcs(&h);
    assert!(up > 10.0 && both == side, "{up} {both}");
    // Two presses on a handle take its own arc away, the other one stays; then the rectangle is one again.
    let twice = |h: &mut Host, side: bool| {
        let at = bend_ui::handles(h, o).at[side as usize].unwrap();
        for down in [true, false, true, false] {
            frame(h, vec![egui::Event::PointerMoved(at), key(at, down)]);
        }
        time.set(time.get() + 1.0);
        frame(h, vec![]);
    };
    twice(&mut h, false);
    assert_eq!(arcs(&h), (0.0, side));
    twice(&mut h, true);
    assert!(arcs(&h) == (0.0, 0.0) && matches!(h.scene.shape(a).unwrap().kind, Kind::Rect { .. }));
    // A text turned a quarter: the handle of the arc along its lines is at its side, and dragging it out bends it.
    let t = h.scene.add(0, Kind::Text(base_core::text::TextData { text: "Text".into(), ..Default::default() }), Xf::rotate(std::f64::consts::FRAC_PI_2).then(Xf::translate(60.0, 0.0)));
    h.ed.sel = vec![t];
    frame(&mut h, vec![]);
    let r = box_on_screen(&h);
    let hs = bend_ui::handles(&h, o);
    let along = hs.at[0].unwrap();
    assert!((along.y - r.center().y).abs() < 0.5 && (along.x < r.min.x || along.x > r.max.x), "{along:?} {r:?}");
    let out = if along.x > r.max.x { egui::vec2(50.0, 0.0) } else { egui::vec2(-50.0, 0.0) };
    pull(&mut h, false, out);
    assert!(matches!(&h.scene.shape(t).unwrap().kind, Kind::Text(d) if d.bend.abs() > 10.0 && d.bend_across == 0.0), "bent along its lines alone");
    let r = box_on_screen(&h);
    let across = bend_ui::handles(&h, o).at[1].unwrap();
    assert!((across.x - r.center().x).abs() < 0.5 && (across.y < r.min.y || across.y > r.max.y), "the other one above or under it: {across:?} {r:?}");
}

/// A text cut into its lines, words or letters: the pieces are texts in its place, its group and its layer, made in one step.
#[test]
fn a_text_is_cut_into_its_lines_words_and_letters() {
    use super::split_text::{can_split, split_texts};
    use base_core::text_split::Split;
    let (mut h, a, b) = host_with_two_rects();
    let t = h.scene.add(1, Kind::Text(base_core::text::TextData { text: "To jest tekst\nktóry jest wielolinijkowy".into(), ..Default::default() }), Xf::rotate(0.3).then(Xf::translate(5.0, 40.0)));
    let c = h.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::IDENTITY);
    h.ed.sel = vec![a, t];
    h.group_selection();
    let group = h.scene.shape(t).unwrap().group;
    assert!(group.is_some());
    // The text alone, picked inside its group.
    h.ed.sel = vec![t];
    let whole = h.scene.shape(t).unwrap().clone();
    let outline = |s: &[&base_core::scene::Shape]| s.iter().filter_map(|s| s.bounds()).reduce(base_core::geom::Rect::union).unwrap();
    let before = outline(&[&whole]);
    let undo = h.undo.len();
    assert!(can_split(&h, Split::Lines) && can_split(&h, Split::Words) && can_split(&h, Split::Letters));
    split_texts(&mut h, Split::Words);
    assert_eq!(h.undo.len(), undo + 1, "one step");
    assert_eq!(h.ed.sel.len(), 6);
    let pieces: Vec<&base_core::scene::Shape> = h.ed.sel.iter().map(|id| h.scene.shape(*id).unwrap()).collect();
    assert!(pieces.iter().all(|p| p.layer == 1 && p.group == group && matches!(&p.kind, Kind::Text(d) if !d.text.contains(' '))));
    assert!(h.scene.shape(t).is_none());
    let after = outline(&pieces);
    assert!(before.min.dist(after.min) < 1e-3 && before.max.dist(after.max) < 1e-3, "{before:?} {after:?}");
    // In the place of the text in the order of drawing: after the rectangles a and b, before c.
    let order: Vec<u64> = h.scene.shapes.iter().map(|s| s.id).collect();
    assert_eq!(&order[..2], &[a, b]);
    assert_eq!(*order.last().unwrap(), c);
    // One word cannot be cut into words, but into letters.
    h.ed.sel = vec![h.ed.sel[0]];
    assert!(!can_split(&h, Split::Words) && !can_split(&h, Split::Lines) && can_split(&h, Split::Letters));
    split_texts(&mut h, Split::Letters);
    assert_eq!(h.ed.sel.len(), 2, "To");
    // A rectangle or a locked text: nothing to cut.
    h.ed.sel = vec![c];
    assert!(!can_split(&h, Split::Letters));
}

/// The arc in Properties is shown while the mouse button is down and made when it is up.
#[test]
fn the_arc_in_properties_is_made_when_it_is_let_go() {
    let (mut h, a, b) = host_with_two_rects();
    h.ed.sel = vec![a, b];
    let ctx = egui::Context::default();
    let draw = |h: &mut Host, events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 900.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| bend_ui::section(h, ui));
        out.textures_delta.clear();
    };
    draw(&mut h, vec![]);
    // Somewhere on the slider, right of its middle.
    let at = egui::pos2(160.0, 48.0);
    let key = |pressed: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    draw(&mut h, vec![egui::Event::PointerMoved(at)]);
    draw(&mut h, vec![key(true)]);
    draw(&mut h, vec![]);
    let live = h.ed.arc_live.as_ref().map(|l| l.arcs.up).expect("shown");
    assert!(live != 0.0 && h.scene.shapes.iter().all(|s| s.bent.is_none()), "not made yet");
    draw(&mut h, vec![key(false)]);
    draw(&mut h, vec![]);
    assert!(h.ed.arc_live.is_none());
    assert_eq!(h.scene.shape(a).unwrap().bent_from().map(|x| x.angle), Some(live));
    assert_eq!(h.scene.shape(b).unwrap().bent_from().map(|x| x.angle), Some(live));
}

/// A whole group is one object to the commands that place objects: what lies in it keeps its place in it.
#[test]
fn a_group_is_aligned_and_copied_as_one_object() {
    let mut h = Host::default();
    let v: Vec<u64> = [(10.0, 0.0, 10.0), (14.0, 20.0, 30.0), (60.0, 5.0, 8.0), (90.0, 40.0, 4.0), (120.0, 80.0, 20.0)].iter().map(|(x, y, w)| h.scene.add(0, Kind::Rect { w: *w, h: 10.0 }, Xf::translate(*x, *y))).collect();
    h.ed.sel = v[0..2].to_vec();
    h.group_selection();
    h.ed.sel = v[2..4].to_vec();
    h.group_selection();
    let start = h.scene.clone();
    let min = |h: &Host, id: u64| h.scene.shape(id).unwrap().bounds().unwrap().min;
    let same_inside = |h: &Host| {
        for p in [[v[0], v[1]], [v[2], v[3]]] {
            let step = |s: &Scene| {
                let at = |id: u64| s.shape(id).unwrap().bounds().unwrap().min;
                Pt::new(at(p[1]).x - at(p[0]).x, at(p[1]).y - at(p[0]).y)
            };
            assert!(step(&h.scene).dist(step(&start)) < 1e-9, "the group is as it was inside");
        }
    };
    let centre = |h: &Host, ids: &[u64]| h.scene.bounds_of(ids).unwrap().center();
    for mode in 0..6 {
        h.scene = start.clone();
        h.ed.sel = v.clone();
        h.align(mode);
        same_inside(&h);
        if mode == 1 {
            assert!((centre(&h, &v[0..2]).x - centre(&h, &v[2..4]).x).abs() < 1e-9 && (centre(&h, &v[0..2]).x - centre(&h, &v[4..]).x).abs() < 1e-9, "on one line");
        }
    }
    // One group alone goes to the edge of the work area, as a single object does.
    h.scene = start.clone();
    h.ed.sel = v[0..2].to_vec();
    h.align(0);
    assert!(h.scene.bounds_of(&v[0..2]).unwrap().min.x.abs() < 1e-9);
    same_inside(&h);
    // A shape picked inside a group is moved alone.
    h.scene = start.clone();
    h.ed.sel = vec![v[1]];
    h.align(0);
    assert!(min(&h, v[1]).x.abs() < 1e-9 && min(&h, v[0]) == start.shape(v[0]).unwrap().bounds().unwrap().min);
    // A locked shape holds its group.
    h.scene = start.clone();
    h.scene.shape_mut(v[0]).unwrap().locked = true;
    h.ed.sel = v.clone();
    h.align(2);
    assert_eq!(min(&h, v[1]), start.shape(v[1]).unwrap().bounds().unwrap().min);
    same_inside(&h);
    // The copies of a circular array that do not turn: the group is moved as one, and every copy is a group of its own.
    for turn in [false, true] {
        h.scene = start.clone();
        h.ed.sel = v[0..4].to_vec();
        h.circle_array(4, 360.0, turn);
        assert_eq!(h.scene.shapes.len(), 5 + 12);
        let mut groups = std::collections::HashSet::new();
        for c in h.scene.shapes[5..].chunks(2) {
            assert!(c[0].group.is_some() && c[0].group == c[1].group && groups.insert(c[0].group));
            let d = c[0].bounds().unwrap().center().dist(c[1].bounds().unwrap().center());
            assert!([(v[0], v[1]), (v[2], v[3])].iter().any(|(a, b)| (d - start.shape(*a).unwrap().bounds().unwrap().center().dist(start.shape(*b).unwrap().bounds().unwrap().center())).abs() < 1e-6), "{d}");
        }
    }
    h.scene = start.clone();
    h.ed.sel = v[0..2].to_vec();
    h.grid_array(2, 1, 100.0, 0.0);
    let copy = &h.scene.shapes[5..];
    assert!(copy.len() == 2 && copy[0].group.is_some() && copy[0].group == copy[1].group && copy[0].group != h.scene.shape(v[0]).unwrap().group);
}

/// A bar longer than the sides of the nesting area goes in along its diagonal, unless the turns are limited in *Nest shapes…*.
#[test]
fn a_shape_is_turned_by_any_angle_to_fit_the_nesting_area() {
    use super::nest_area;
    let mut h = Host::default();
    let area = h.scene.add(0, Kind::Rect { w: 100.0, h: 80.0 }, Xf::translate(50.0, 50.0));
    h.scene.shape_mut(area).unwrap().nest_area = true;
    let bar = h.scene.add(1, Kind::Rect { w: 110.0, h: 6.0 }, Xf::translate(400.0, 400.0));
    h.ed.sel = vec![bar];
    h.ed.design.turns = 4;
    nest_area::nest_into_area(&mut h);
    assert_eq!(h.said(), crate::i18n::tr("Nothing fits in the nesting area."));
    h.ed.design.turns = super::design_ui::DesignState::default().turns;
    nest_area::nest_into_area(&mut h);
    let (a, b) = (h.scene.shape(area).unwrap().bounds().unwrap(), h.scene.shape(bar).unwrap().bounds().unwrap());
    assert!(b.min.x >= a.min.x && b.max.x <= a.max.x && b.min.y >= a.min.y && b.max.y <= a.max.y, "{b:?} in {a:?}");
}

/// At the highest zoom a circle is drawn round, is picked on the line that is drawn, and the picture has few lines.
#[test]
fn the_highest_zoom_draws_a_round_circle_and_picks_it() {
    let mut h = Host::default();
    let r = 50.0;
    let id = h.scene.add(0, Kind::Ellipse { w: 2.0 * r, h: 2.0 * r }, Xf::translate(100.0, 100.0));
    let area = h.scene.add(0, Kind::Rect { w: 400.0, h: 400.0 }, Xf::translate(0.0, 0.0));
    h.scene.shape_mut(area).unwrap().nest_area = true;
    let ctx = egui::Context::default();
    h.ed.view.need_fit = false;
    h.ed.view.auto_fit = false;
    for _ in 0..40 {
        h.zoom_about_centre(2.0);
    }
    assert_eq!(super::zoom_percent(h.ed.view.zoom), 100_000.0);
    // In the middle between two points of the 128 of the circle, where the rough line is furthest from the round one.
    let turn = std::f64::consts::TAU * 16.5 / 128.0;
    let p = Pt::new(150.0 + r * turn.cos(), 150.0 + r * turn.sin());
    let rough = h.scene.shape(id).unwrap().polys()[0].dist_to(p);
    let (w, high) = h.ed.canvas_avail;
    let at = h.w2s(egui::Pos2::ZERO, p);
    h.ed.view.pan += egui::vec2(w / 2.0, high / 2.0) - at.to_vec2();
    assert!(rough * h.ed.view.zoom as f64 > 20.0, "the line of the job is {rough} mm off here");
    assert!(h.drawn_polys(h.scene.shape(id).unwrap())[0].dist_to(p) * (h.ed.view.zoom as f64) < 0.5);
    assert_eq!(h.hit_shape(p), Some(id));
    let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, high))), ..Default::default() }, |ui| {
        egui::CentralPanel::no_frame().show(ui, |ui| h.canvas(ui));
    });
    out.textures_delta.clear();
    assert!(out.shapes.len() < 5_000, "{} shapes", out.shapes.len());
}

/// The outline of an O and its hole are two objects of a group after tracing; what fills or offsets them keeps the hole.
#[test]
fn a_traced_hole_stays_a_hole_in_the_group() {
    use base_core::ops::BoolOp;
    let traced = || {
        let mut h = Host::default();
        let gray = (0..60 * 60).map(|i| { let r = ((i % 60) as f64 - 29.5).hypot((i / 60) as f64 - 29.5); if (12.0..24.0).contains(&r) { 0 } else { 255 } }).collect();
        let im = base_core::image::ImageData { name: "o".into(), px_w: 60, px_h: 60, gray, w: 60.0, h: 60.0, invert: false };
        let id = h.scene.add(0, Kind::Image(im), Xf::IDENTITY);
        h.ed.sel = vec![id];
        h.open_trace();
        let d = h.ed.trace_dlg.take().unwrap();
        h.apply_trace(&d);
        h.scene.shapes.retain(|s| s.id != id);
        assert_eq!(h.scene.shapes.len(), 2);
        assert!(h.scene.shapes[0].group.is_some() && h.scene.shapes[0].group == h.scene.shapes[1].group && h.ed.sel.len() == 2);
        h
    };
    let area = |h: &Host| base_core::ops::normalize(&h.scene.shapes.iter().flat_map(|s| s.polys()).collect::<Vec<_>>()).iter().map(|p| p.area()).sum::<f64>().abs();
    let ring = |a: f64, b: f64| std::f64::consts::PI * (a * a - b * b);
    // Offset: the ring gets wider on both sides.
    let mut h = traced();
    let was = area(&h);
    assert!((was - ring(24.0, 12.0)).abs() < 25.0, "{was}");
    h.offset_selected(2.0, false);
    assert_eq!(h.scene.shapes.len(), 1);
    assert!((area(&h) - ring(26.0, 10.0)).abs() < 35.0, "{}", area(&h));
    // Beside another shape the group is one thing with its hole.
    let mut h = traced();
    let far = h.scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(100.0, 100.0));
    h.ed.sel.push(far);
    h.bool_op(BoolOp::Union);
    assert!(h.scene.shapes.len() == 1 && (area(&h) - was - 25.0).abs() < 1.0, "{}", area(&h));
    // As a picture the middle is white.
    let mut h = traced();
    super::to_image::open(&mut h);
    let im = h.ed.to_image_dlg.as_ref().unwrap().result();
    let at = |x: f64, y: f64| im.gray[(y * im.px_h as f64) as usize * im.px_w as usize + (x * im.px_w as f64) as usize];
    assert_eq!((at(0.5, 0.5), at(0.1, 0.5)), (255, 0));
}

/// A picture of 10 × 10 pixels, 2 mm each, at (10, 20) on layer 3, open in the photo editor.
fn photo_host() -> (Host, u64) {
    let mut h = Host::default();
    let gray = (0..100).map(|i| (i * 2) as u8).collect();
    let im = base_core::image::ImageData { name: "p.png".into(), px_w: 10, px_h: 10, gray, w: 20.0, h: 20.0, invert: false };
    let pic = h.scene.add(3, Kind::Image(im), Xf::translate(10.0, 20.0));
    h.ed.sel = vec![pic];
    crate::editor::photo_edit::open(&mut h);
    assert!(h.ed.photo_dlg.is_some());
    (h, pic)
}

fn picture(h: &Host, id: u64) -> (base_core::image::ImageData, Xf, usize) {
    let s = h.scene.shape(id).unwrap();
    match &s.kind {
        Kind::Image(im) => (im.clone(), s.xf, s.layer),
        _ => panic!("not a picture"),
    }
}

#[test]
fn a_part_copied_in_the_photo_editor_is_pasted_as_a_new_picture_where_it_was() {
    use crate::editor::photo_edit::{take_clip, ClipCmd};
    let (mut h, pic) = photo_host();
    h.ed.photo_dlg.as_mut().unwrap().canvas.select((2.0, 3.0), (6.0, 8.0));
    // Copy of the menu (Ctrl+C): the picture goes to the clipboard, not the shapes of the drawing.
    h.copy();
    let clip = h.clip_img.clone().expect("the part is in the clipboard");
    assert_eq!((clip.w, clip.h), (4, 5));
    assert_eq!(clip.rgba[0], (3 * 10 + 2) as u8 * 2, "its first pixel");
    assert!(h.ed.clipboard.is_empty(), "no shapes were copied");
    let before = h.scene.shapes.len();
    h.paste();
    assert_eq!(h.scene.shapes.len(), before + 1);
    let new = h.scene.shapes.last().unwrap().id;
    let (im, xf, layer) = picture(&h, new);
    assert_eq!((im.px_w, im.px_h, im.w, im.h, layer), (4, 5, 8.0, 10.0, 3));
    assert_eq!(xf, Xf::translate(14.0, 26.0), "where the part lies on the page");
    assert_eq!(h.ed.sel, vec![new]);
    assert!(h.ed.photo_dlg.is_some(), "the editor stays open");
    // The picture being edited has not changed.
    assert_eq!(picture(&h, pic).0.px_w, 10);
    // Cut: the part goes to the clipboard and white is left.
    std::thread::sleep(std::time::Duration::from_millis(450));
    take_clip(&mut h, ClipCmd::Cut);
    let d = h.ed.photo_dlg.as_ref().unwrap();
    assert_eq!(d.canvas.gray[3 * 10 + 2], 255);
    assert_eq!(d.canvas.gray[0], 0, "outside the selection");
}

#[test]
fn a_picture_from_elsewhere_is_pasted_at_the_corner_of_the_edited_one() {
    let (mut h, _) = photo_host();
    h.clip_img = Some(clip(3, 2, 0));
    h.paste();
    let new = h.scene.shapes.last().unwrap().id;
    let (im, xf, _) = picture(&h, new);
    assert_eq!((im.px_w, im.px_h, im.w, im.h), (3, 2, 6.0, 4.0), "as many millimetres to a pixel as the edited picture");
    assert_eq!(xf, Xf::translate(10.0, 20.0));
    assert!(im.gray.iter().all(|g| *g == 0));
    // Nothing in the clipboard: a note, nothing pasted.
    let (mut h, _) = photo_host();
    h.clip_img = None;
    let n = h.scene.shapes.len();
    h.paste();
    assert_eq!(h.scene.shapes.len(), n);
}

#[test]
fn a_cropped_picture_keeps_its_place_on_the_page() {
    use crate::editor::photo_edit::{apply, take_clip, ClipCmd};
    let (mut h, pic) = photo_host();
    h.ed.photo_dlg.as_mut().unwrap().canvas.select((2.0, 3.0), (6.0, 8.0));
    take_clip(&mut h, ClipCmd::Crop);
    let mut d = h.ed.photo_dlg.take().unwrap();
    assert!(apply(&mut h, &mut d));
    let (im, xf, _) = picture(&h, pic);
    assert_eq!((im.px_w, im.px_h, im.w, im.h), (4, 5, 8.0, 10.0));
    assert_eq!(xf, Xf::translate(14.0, 26.0));
    assert_eq!(im.gray[0], 64, "the pixel (2, 3)");
    // One step of undo of the drawing brings the whole picture back.
    assert_eq!(h.undo.len(), 1);
    assert!(matches!(&h.undo[0].shape(pic).unwrap().kind, Kind::Image(im) if im.px_w == 10));
}

#[test]
fn the_keys_of_the_drawing_reach_the_photo_editor_while_it_is_open() {
    let (mut h, pic) = photo_host();
    h.ed.photo_dlg.as_mut().unwrap().canvas.select((0.0, 0.0), (2.0, 2.0));
    let ctx = egui::Context::default();
    let key = |k: egui::Key| egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    let mut out = ctx.run_ui(egui::RawInput { events: vec![key(egui::Key::Delete), key(egui::Key::ArrowRight)], ..Default::default() }, |ui| crate::editor::plain_keys(&mut h, ui.ctx(), true));
    out.textures_delta.clear();
    assert!(h.scene.shape(pic).is_some(), "Delete did not take the picture away");
    assert_eq!(picture(&h, pic).1, Xf::translate(10.0, 20.0), "the arrow did not move it");
    let d = h.ed.photo_dlg.as_ref().unwrap();
    assert_eq!(d.canvas.gray[0], 255, "Delete made the selection white");
    // Select all of the menu selects the whole picture, not the shapes.
    h.select_all();
    assert_eq!(h.ed.photo_dlg.as_ref().unwrap().canvas.sel, Some([0, 0, 10, 10]));
    // Delete and Duplicate of the menu do not touch the drawing either.
    h.clip_img = Some(clip(3, 3, 0));
    let n = h.scene.shapes.len();
    h.delete_selection();
    h.duplicate();
    assert_eq!(h.scene.shapes.len(), n);
    assert!(h.ed.photo_dlg.as_ref().unwrap().canvas.gray.iter().all(|g| *g == 255), "Delete made the whole selection white");
}

/// The handle inside a corner of a shape: dragged inwards it rounds the corners, shown on the way and made in one step when it is let go;
/// taken again it goes on from there, Escape gives it up, and a double click makes the rectangle what it was.
#[test]
fn the_handle_in_a_corner_rounds_the_corners() {
    use super::canvas::EditorCanvas;
    let (mut h, a, b) = host_with_two_rects();
    h.ed.view.auto_fit = false;
    h.ed.view.need_fit = false;
    h.ed.view.zoom = 20.0;
    h.ed.view.pan = egui::vec2(200.0, 200.0);
    h.ed.sel = vec![a];
    let ctx = egui::Context::default();
    let time = std::cell::Cell::new(0.0);
    let frame = |h: &mut Host, events: Vec<egui::Event>| {
        time.set(time.get() + 0.05);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), time: Some(time.get()), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| h.canvas(ui));
        });
        out.textures_delta.clear();
    };
    let key = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(&mut h, vec![]);
    let o = h.ed.canvas_origin;
    let at = |h: &Host| round_ui::handle(h, o).expect("the handle").at;
    let before = h.scene.shapes.clone();
    let corner = h.w2s(o, h.scene.shape(a).unwrap().bounds().unwrap().min);
    let first = at(&h);
    assert!(first.x > corner.x + 10.0 && first.y > corner.y + 10.0, "inside the corner");
    let pull = |h: &mut Host, by: egui::Vec2, let_go: bool| {
        let p = at(h);
        frame(h, vec![egui::Event::PointerMoved(p)]);
        frame(h, vec![key(p, true)]);
        for i in 1..=5 {
            frame(h, vec![egui::Event::PointerMoved(p + by * (i as f32 / 5.0))]);
        }
        assert!(h.ed.round_live.is_some() && round_ui::preview(h).len() == 1);
        if let_go {
            frame(h, vec![key(p + by, false)]);
            frame(h, vec![]);
            assert!(h.ed.round_live.is_none() && h.ed.drag.is_none());
        }
        p + by
    };
    // 40 points each way are 2 mm: the centre of the arc goes with the mouse.
    let undo = h.undo.len();
    pull(&mut h, egui::vec2(40.0, 40.0), true);
    let s = h.scene.shape(a).unwrap();
    assert!((s.corner_radius() - 2.0).abs() < 1e-9, "{}", s.corner_radius());
    assert_eq!(h.undo.len(), undo + 1, "one step");
    assert!((at(&h) - first - egui::vec2(40.0, 40.0)).length() < 0.5, "the handle stays under the mouse");
    pull(&mut h, egui::vec2(-20.0, -20.0), true);
    assert!((h.scene.shape(a).unwrap().corner_radius() - 1.0).abs() < 1e-9);
    // Escape.
    let end = pull(&mut h, egui::vec2(30.0, 30.0), false);
    let escape = egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
    let mut out = ctx.run_ui(egui::RawInput { events: vec![escape], ..Default::default() }, |ui| super::keys::plain_keys(&mut h, ui.ctx(), true));
    out.textures_delta.clear();
    frame(&mut h, vec![key(end, false)]);
    frame(&mut h, vec![]);
    assert!((h.scene.shape(a).unwrap().corner_radius() - 1.0).abs() < 1e-9 && h.ed.sel == vec![a]);
    // Two presses: the very rectangle of before.
    let p = at(&h);
    for down in [true, false, true, false] {
        frame(&mut h, vec![egui::Event::PointerMoved(p), key(p, down)]);
    }
    frame(&mut h, vec![]);
    assert!(h.scene.shapes == before && h.ed.tool == Tool::Select);
    // None for several shapes, a locked one, a text, or one that is small on the screen.
    h.ed.sel = vec![a, b];
    assert!(round_ui::handle(&h, o).is_none());
    h.ed.sel = vec![a];
    h.ed.view.zoom = 4.0;
    assert!(round_ui::handle(&h, o).is_none());
    h.ed.view.zoom = 20.0;
    h.scene.shape_mut(a).unwrap().locked = true;
    assert!(round_ui::handle(&h, o).is_none());
}

/// The radius in Properties and in the window: for all that is selected, texts too, and 0 takes it away.
#[test]
fn the_radius_in_properties_and_in_the_window() {
    use super::shape_ops::EditorShapeOps;
    let (mut h, a, b) = host_with_two_rects();
    let t = h.scene.add(0, Kind::Text(base_core::text::TextData { text: "Rogi".into(), ..Default::default() }), Xf::translate(0.0, 50.0));
    h.ed.sel = vec![a, b, t];
    let before = h.scene.shapes.clone();
    let ctx = egui::Context::default();
    let draw = |h: &mut Host, events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 900.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| round_ui::section(h, ui));
        out.textures_delta.clear();
    };
    draw(&mut h, vec![]);
    let at = egui::pos2(60.0, 48.0);
    let key = |pressed: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    draw(&mut h, vec![egui::Event::PointerMoved(at)]);
    draw(&mut h, vec![key(true)]);
    draw(&mut h, vec![]);
    let live = h.ed.round_live.as_ref().map(|l| l.radius).expect("shown");
    assert!(live > 0.0 && h.scene.shapes == before, "not made yet");
    draw(&mut h, vec![key(false)]);
    draw(&mut h, vec![]);
    assert!(h.ed.round_live.is_none() && [a, b, t].iter().all(|id| (h.scene.shape(*id).unwrap().corner_radius() - live).abs() < 1e-9));
    // The window starts with it, and changes it from the sharp corners.
    round_ui::open(&mut h);
    assert!(h.ed.show_round && (h.ed.fillet_radius - live).abs() < 1e-9);
    h.round_corners(0.5);
    assert!([a, b, t].iter().all(|id| (h.scene.shape(*id).unwrap().corner_radius() - 0.5).abs() < 1e-9));
    let undo = h.undo.len();
    h.round_corners(0.5);
    assert_eq!(h.undo.len(), undo, "the same again is no step");
    h.round_corners(0.0);
    assert!(h.scene.shapes == before);
}

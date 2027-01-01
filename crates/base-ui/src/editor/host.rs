//! What an editor needs from the application that hosts it, and the editing operations built on that.
//!
//! The application implements the required methods of `EditorHost` (where its scene and its `EditorState` are, how
//! its undo works, which layers are shown); everything else is provided here.
use crate::units_ui::UnitAfter;
use super::canvas::CanvasView;
use super::{handle_pts, EditorState, NodeRef, Tool};
use base_core::bezier::{Contour, Node};
use base_core::geom::{Pt, Rect, Xf};
use base_core::scene::{Kind, Scene};
use crate::i18n::{tr, trf};
use egui::{Pos2, Vec2};

pub trait EditorHost: Sized {
    fn ed(&self) -> &EditorState;
    fn ed_mut(&mut self) -> &mut EditorState;
    fn scene(&self) -> &Scene;
    fn scene_mut(&mut self) -> &mut Scene;
    /// Is the layer (group) of a shape shown? Hidden shapes cannot be picked.
    fn layer_visible(&self, layer: usize) -> bool;
    /// Remember the state for undo (called before a change) and note that something changed.
    fn checkpoint(&mut self);
    fn touch(&mut self);
    /// Undo and redo the last change, and whether there is something to undo or redo.
    fn undo(&mut self);
    fn redo(&mut self);
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;
    /// Forget the state remembered by the last `checkpoint` (nothing was changed after all).
    fn drop_checkpoint(&mut self);
    /// A button that deletes something; applications may draw it with an icon.
    fn delete_button(&self, ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
        ui.add_enabled(enabled, egui::Button::new(text))
    }
    /// The two buttons at the bottom of the tool palette: open the window of the shape generators (plugins), and the search
    /// for clipart on the internet.
    fn open_shape_generators(&mut self);
    fn open_online_clipart_search(&mut self, ctx: &egui::Context);
    /// Does the program talk to a machine? Without one, the View options leave out what is about G-code and the console.
    fn has_machine(&self) -> bool {
        true
    }
    /// Show a message in the status line.
    fn say(&mut self, msg: String);
    /// Can the program open new sheets (drawings in tabs of their own, with the same layers and material) for what a nesting
    /// does not fit on this one?
    fn can_add_sheets(&self) -> bool {
        false
    }
    /// Open a new sheet for every list of shapes (already in their places), and show this drawing again. The number opened.
    fn add_sheets(&mut self, sheets: Vec<Vec<base_core::scene::Shape>>) -> usize {
        let _ = sheets;
        0
    }
    /// Does the program keep no-go zones for its device (the right-click entry "Add as no-go zone")?
    fn can_add_zones(&self) -> bool {
        false
    }
    /// Add these zones to the device and keep them (the shapes they were made of are deleted by the editor).
    fn add_zones(&mut self, zones: Vec<base_core::zones::Zone>) {
        let _ = zones;
    }
    /// The message now shown in the status line.
    fn said(&self) -> &str;

    // ---- what the application tells the canvas ----

    /// Size of the work area in millimetres.
    fn work_size(&self) -> (f64, f64);
    /// How the work area counts its numbers (rulers, grid, pointer, X and Y in Properties): as the machine counts them in its
    /// G-code. The default: the zero at the front left, Y up.
    fn work_axes(&self) -> super::WorkAxes {
        super::WorkAxes::front_left(self.work_size().1)
    }
    /// The picture in the clipboard of the system (the tests give their own).
    fn clipboard_image(&self) -> Option<crate::clip_image::ClipImage> {
        crate::clip_image::read()
    }
    /// Put a picture into the clipboard of the system (the tests keep it themselves).
    fn set_clipboard_image(&mut self, img: crate::clip_image::ClipImage) {
        crate::clip_image::write(img)
    }
    /// The units the machine works in (its G-code is in them). The dimensions show them beside the units of the program when one is
    /// metric and the other imperial.
    fn machine_units(&self) -> base_core::units::Units {
        self.units()
    }
    /// The units rulers and fields show.
    fn units(&self) -> base_core::units::Units;
    /// Colour of the space around the work area, and of the work area itself.
    fn workspace_fill(&self) -> egui::Color32;
    fn bed_fill(&self) -> egui::Color32;
    /// More options of the program, at the end of the window with the view options.
    fn view_options_extra(&mut self, _ui: &mut egui::Ui) {}
    /// The colour a layer's shapes are drawn in, or `None` when the layer is hidden. Dimmed layers return a dimmed colour.
    fn shape_color(&self, layer: usize) -> Option<egui::Color32>;
    /// Is the shape drawn with a dashed line (a shape the program uses but does not make, such as the boundary of a carving)?
    fn shape_dashed(&self, _s: &base_core::scene::Shape) -> bool {
        false
    }
    /// The plain colour of a layer (for the outline of a shape being drawn).
    fn layer_color(&self, layer: usize) -> egui::Color32;
    /// The radius the window of the dogbone corners starts with (the radius of the bit of the layer, in a milling program).
    fn bone_radius_default(&self) -> f64 {
        1.5
    }
    /// The layer a style trace of a picture on `picture_layer` puts its lines on: one that draws (burns, mills) lines. By
    /// default the first layer without shapes, other than the picture's; a program whose layers do other things gives its own.
    fn line_layer(&self, picture_layer: usize) -> usize {
        (0..self.layer_count()).find(|&l| l != picture_layer && !self.scene().shapes.iter().any(|s| s.layer == l)).unwrap_or(picture_layer)
    }
    /// Make the layer draw the lines put on it (a style trace is about to fill it). Nothing to do by default.
    fn make_line_layer(&mut self, _layer: usize) {}
    /// How many layers the program has.
    fn layer_count(&self) -> usize {
        base_core::layers::LAYER_COUNT
    }
    /// The name of a layer as the program shows it (in a list of layers to choose from).
    fn layer_name(&self, layer: usize) -> String {
        self.layer_title(layer)
    }
    /// The name of a layer, for the files that are written (SVG groups, DXF layers).
    fn layer_title(&self, layer: usize) -> String {
        format!("Layer {}", layer + 1)
    }
    /// How a layer cuts, for a LightBurn project that is exported (`None`: LightBurn's own settings; a laser program gives its own).
    fn lightburn_cut(&self, _layer: usize) -> Option<base_core::lightburn::Cut> {
        None
    }
    /// The first part of the name of an exported file (the name of the project; "drawing" when it has none).
    fn export_stem(&self) -> String {
        "drawing".into()
    }
    /// Draw the pictures faintly (while a preview is shown over them).
    fn dim_pictures(&self) -> bool {
        false
    }

    /// The panes of the central area, when the program has them (see `work_panes`).
    fn panes_mut(&mut self) -> Option<&mut crate::work_panes::Panes> {
        None
    }
    /// The picture of a camera, to put under the drawing (with its name); `None` where there is no camera.
    fn background_camera_image(&self) -> Option<(egui::ColorImage, String)> {
        None
    }
    /// The camera of the device in use, whose reference points align the overlay; `None` where there is no camera.
    fn overlay_camera(&mut self) -> Option<&mut base_core::camimg::CameraSource> {
        None
    }
    /// The reference points of the camera were changed: keep them with the device.
    fn overlay_camera_changed(&mut self) {}
    /// The overlay follows the camera: keep the camera running and say how many pictures it has given so far.
    fn live_camera(&mut self, _ctx: &egui::Context) -> Option<u64> {
        None
    }
    /// What is wrong with the camera, if anything.
    fn camera_error(&self) -> String {
        String::new()
    }
    /// The corners and the opacity kept for the overlay of this device, for a new picture. They win over the reference points, which are
    /// used only when *Align by the points* is pressed then. `None`: the corners of the work area, or the reference points of the camera.
    fn overlay_calibration(&self) -> Option<([base_core::geom::Pt; 4], f32)> {
        None
    }
    /// The picture changed by hand: moved, shown or hidden, replaced or removed; not when the next frame of a camera came.
    fn overlay_changed(&mut self) {}
    /// Is the window the one of a camera overlay, even when no camera with reference points is set up?
    fn overlay_is_camera(&mut self) -> bool {
        self.overlay_camera().is_some()
    }
    /// Can the camera be started now?
    fn overlay_can_start_camera(&self) -> bool {
        true
    }
    /// What the program adds to the window of a camera overlay: the choice of the camera.
    fn overlay_camera_ui(&mut self, _ui: &mut egui::Ui) {}

    /// Drawn after the work area and its grid: markings of the machine, zones, home, the live position.
    fn paint_work_area(&mut self, _v: &CanvasView) {}
    /// Drawn under the shapes (a camera picture).
    fn paint_under_shapes(&mut self, _v: &CanvasView) {}
    /// Drawn over the shapes (a tool path preview).
    fn paint_over_shapes(&mut self, _v: &CanvasView) {}
    /// The ghosts of the other side of a two-sided job as they lie under this side (turned over), while they are shown; nothing
    /// otherwise. They can be selected (`EditorState::ghost_sel`) to align and snap to, and are never moved.
    fn ghost_shapes(&self) -> Vec<base_core::scene::Shape> {
        vec![]
    }
    /// A click of the selection tool on no shape and no ghost, at `p` (millimetres of the drawing): a program can act on it (the
    /// face of a post or a block unfolded there is shown). True when it did.
    fn click_empty(&mut self, _p: base_core::geom::Pt) -> bool {
        false
    }
    /// Draw the mark of a locked shape inside `rect`.
    fn paint_lock(&self, ui: &egui::Ui, rect: egui::Rect) {
        crate::icons::paint(ui, rect, "lock", crate::theme::accent());
    }
    /// Let the application take the pointer for itself (dragging the corners of a camera picture): return true
    /// while it does, and the canvas leaves the tools alone.
    fn pointer_claimed(&mut self, _resp: &egui::Response, _origin: Pos2, _press: Option<Pos2>, _hover: Option<Pos2>) -> bool {
        false
    }
    /// The context menu of the canvas. The standard one (copy, paste, group, lock, flip, arrange, pictures) unless the
    /// application draws its own.
    fn canvas_context_menu(&mut self, ui: &mut egui::Ui, resp: &egui::Response)
    where
        Self: Sized,
    {
        super::context_menu(self, ui, resp);
    }
    /// The text tool was clicked at `at`.
    fn place_text(&mut self, at: Pt) {
        super::text_ui::place(self, at);
    }
    /// Show the Properties tab of the right panel: what was just placed is edited there.
    fn show_properties_tab(&mut self) {}

    // ---- the view ----

    /// Space held down: pan with the hand tool, and go back to the previous tool when it is released.
    fn update_space(&mut self, down: bool) {
        if down && self.ed().space_prev.is_none() {
            if self.ed().tool != Tool::Pan {
                let tool = self.ed().tool;
                self.ed_mut().space_prev = Some(tool);
                self.ed_mut().tool = Tool::Pan;
                self.ed_mut().pen_pts.clear();
            }
        } else if !down {
            if let Some(t) = self.ed_mut().space_prev.take() {
                if self.ed().tool == Tool::Pan {
                    self.ed_mut().tool = t;
                }
            }
        }
    }

    /// A second Escape within half a second goes back to the select tool.
    fn note_escape(&mut self, now: f64) {
        if now - self.ed().esc_time < 0.5 {
            self.ed_mut().tool = Tool::Select;
            self.ed_mut().esc_time = -10.0;
        } else {
            self.ed_mut().esc_time = now;
        }
    }

    /// Give the polygon or spiral drawn last the number of sides / turns now set, keeping its place and size.
    fn reshape_last(&mut self, tool: Tool) {
        super::keys::reshaped(self, tool);
    }

    /// Screen position of a point of the work area; `o` is the top-left corner of the canvas.
    fn w2s(&self, o: Pos2, p: Pt) -> Pos2 {
        let v = &self.ed().view;
        o + v.pan + egui::vec2(p.x as f32 * v.zoom, p.y as f32 * v.zoom)
    }
    /// The point of the work area under a screen position.
    fn s2w(&self, o: Pos2, s: Pos2) -> Pt {
        let v = &self.ed().view;
        let d: Vec2 = s - o - v.pan;
        Pt::new((d.x / v.zoom) as f64, (d.y / v.zoom) as f64)
    }
    /// The outlines of a shape as they are drawn and clicked: zoomed in far, the curves that are in sight to a quarter of a pixel, so
    /// that a circle stays round (the job has them to [`base_core::DEFAULT_FLATTEN_TOL`]).
    fn drawn_polys(&self, s: &base_core::scene::Shape) -> Vec<base_core::geom::Polyline> {
        let v = &self.ed().view;
        if v.zoom <= super::FINE_ZOOM {
            return s.polys();
        }
        let (w, h) = self.ed().canvas_avail;
        let at = |x: f32, y: f32| self.s2w(Pos2::ZERO, egui::pos2(x, y));
        s.polys_in_view(0.25 / v.zoom as f64, &Rect { min: at(-50.0, -50.0), max: at(w + 50.0, h + 50.0) })
    }
    /// Zoom by `f` around the middle of the canvas.
    fn zoom_about_centre(&mut self, f: f32) {
        let (w, h) = self.ed().canvas_avail;
        let mid = egui::vec2(w / 2.0, h / 2.0);
        let v = &mut self.ed_mut().view;
        let before = (mid - v.pan) / v.zoom;
        v.zoom = (v.zoom * f).clamp(super::MIN_ZOOM, super::MAX_ZOOM);
        v.pan = mid - before * v.zoom;
        v.auto_fit = false;
    }
    /// `p` moved to the grid (the secondary one too, when it is on) when snapping is on.
    fn snapped(&self, p: Pt) -> Pt {
        let ed = self.ed();
        if ed.snap {
            // The grid goes through the zero of the machine.
            self.work_axes().snap(p, |v| ed.to_grid(v))
        } else {
            p
        }
    }

    // ---- selection and picking ----

    fn sel_bounds(&self) -> Option<Rect> {
        self.scene().bounds_of(&self.ed().sel)
    }

    /// A point for the ruler under the screen position `m`, with what it is: a node, the middle of a segment or the centre of a circle
    /// near it (8 points), or else the point on the grid when snapping is on, or the point itself.
    fn measure_snap(&self, o: Pos2, m: Pos2) -> (Pt, Option<super::ruler::SnapKind>) {
        let w = self.s2w(o, m);
        let tol = 8.0 / self.ed().view.zoom.max(1e-6) as f64;
        let ghosts = self.ghost_shapes();
        match super::ruler::snap(self.scene().shapes.iter().filter(|s| self.layer_visible(s.layer)).chain(ghosts.iter()), w, tol) {
            Some((p, k)) => (p, Some(k)),
            None => (self.snapped(w), None),
        }
    }

    fn measure_point(&self, o: Pos2, m: Pos2) -> Pt {
        self.measure_snap(o, m).0
    }

    /// What a click of the ruler at the screen position `m` measures on a shape (within 6 points), if anything.
    fn measure_pick(&self, o: Pos2, m: Pos2) -> Option<super::Measure> {
        let tol = 6.0 / self.ed().view.zoom.max(1e-6) as f64;
        super::ruler::pick(self.scene(), &|s| self.layer_visible(s.layer), self.s2w(o, m), tol)
    }

    /// The ghost under `p` (on its outline, or the smallest closed one round the point), when no shape of this side is there.
    fn hit_ghost(&self, p: Pt) -> Option<u64> {
        if let Some(id) = self.ghost_line(p) {
            return Some(id);
        }
        let ghosts = self.ghost_shapes();
        ghosts
            .iter()
            .filter_map(|s| {
                let polys = self.drawn_polys(s);
                let inside = polys.iter().filter(|q| q.closed).fold(false, |a, q| a ^ q.contains(p));
                inside.then(|| (s.id, polys.iter().map(|q| q.area().abs()).sum::<f64>()))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// The ghost whose line is under `p`.
    fn ghost_line(&self, p: Pt) -> Option<u64> {
        let tol = 5.0 / self.ed().view.zoom as f64;
        self.ghost_shapes().iter().rev().find(|s| self.drawn_polys(s).iter().any(|q| q.dist_to(p) <= tol)).map(|s| s.id)
    }

    /// The box of the selected ghosts (while they are shown).
    fn ghost_sel_bounds(&self) -> Option<Rect> {
        let sel = &self.ed().ghost_sel;
        if sel.is_empty() {
            return None;
        }
        self.ghost_shapes().iter().filter(|s| sel.contains(&s.id)).filter_map(|s| s.bounds()).reduce(Rect::union)
    }

    /// The shape a click at `p` picks: on a line first, else the smallest closed shape round the point.
    fn hit_shape(&self, p: Pt) -> Option<u64> {
        // A nesting area is picked by its outline only.
        self.shape_under(p, &|s| !s.nest_area)
    }

    /// The shape a drag from `p` takes hold of: one whose line is there, or a picture or a letter under the point. A drag inside any
    /// other shape, as in a frame round the whole work, starts a selection rectangle.
    fn grab_shape(&self, p: Pt) -> Option<u64> {
        self.shape_under(p, &super::is_solid)
    }

    /// The shape whose line is under `p`, else the smallest of those that are `solid` with the point inside.
    fn shape_under(&self, p: Pt, solid: &dyn Fn(&base_core::scene::Shape) -> bool) -> Option<u64> {
        let tol = 5.0 / self.ed().view.zoom as f64;
        // Only those with the point in their box: the others are neither near it nor round it.
        let near = |s: &&base_core::scene::Shape| s.bounds().is_some_and(|b| p.x >= b.min.x - tol && p.x <= b.max.x + tol && p.y >= b.min.y - tol && p.y <= b.max.y + tol);
        let near: Vec<_> = self.scene().shapes.iter().rev().filter(|s| self.layer_visible(s.layer)).filter(near).collect();
        let visible = || near.iter().copied();
        if let Some(s) = visible().find(|s| self.drawn_polys(s).iter().any(|q| q.dist_to(p) <= tol)) {
            return Some(s.id);
        }
        visible()
            .filter(|s| solid(s))
            .filter_map(|s| {
                let polys = self.drawn_polys(s);
                let inside = polys.iter().filter(|q| q.closed).fold(false, |a, q| a ^ q.contains(p));
                inside.then(|| (s.id, polys.iter().map(|q| q.area().abs()).sum::<f64>()))
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .map(|(id, _)| id)
    }

    /// The resize handle of the selection under the mouse.
    fn hit_handle(&self, o: Pos2, mouse: Pos2) -> Option<usize> {
        let b = self.sel_bounds()?;
        handle_pts(&b).iter().position(|h| self.w2s(o, *h).distance(mouse) <= 8.0)
    }

    /// Shapes picked by a selection rectangle: dragged left to right only what lies wholly inside,
    /// right to left everything whose line (or picture, or letter) the rectangle touches: not the frame it is drawn in. Groups are
    /// completed by the caller.
    fn marquee_hits(&self, r: &Rect, left_to_right: bool) -> Vec<u64> {
        self.scene()
            .shapes
            .iter()
            .filter(|s| self.layer_visible(s.layer))
            .filter(|s| {
                if left_to_right {
                    s.bounds().is_some_and(|b| r.contains(b.min) && r.contains(b.max))
                } else if super::is_solid(s) {
                    s.intersects_rect(r)
                } else {
                    // Only the line counts: as an open one it has no inside.
                    s.polys().into_iter().any(|mut q| {
                        if q.closed {
                            q.closed = false;
                            q.pts.extend(q.pts.first().copied());
                        }
                        q.intersects_rect(r)
                    })
                }
            })
            .map(|s| s.id)
            .collect()
    }

    // ---- nodes of Bézier shapes ----

    /// Selected Bézier shapes with their id.
    fn bezier_shapes(&self) -> Vec<(u64, &Vec<Contour>)> {
        self.ed()
            .sel
            .iter()
            .filter_map(|id| {
                let s = self.scene().shape(*id).filter(|s| !s.locked)?;
                match &s.kind {
                    Kind::Bezier(cs) => Some((*id, cs)),
                    _ => None,
                }
            })
            .collect()
    }

    fn hit_node(&self, o: Pos2, mouse: Pos2) -> Option<NodeRef> {
        let mut best: Option<(f32, NodeRef)> = None;
        for (id, cs) in self.bezier_shapes() {
            for (ci, c) in cs.iter().enumerate() {
                for (ni, n) in c.nodes.iter().enumerate() {
                    let d = self.w2s(o, n.p).distance(mouse);
                    if d <= 8.0 && best.map_or(true, |b| d < b.0) {
                        best = Some((d, (id, ci, ni)));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// A handle of a selected node under the mouse: (node, is_outgoing).
    fn hit_node_handle(&self, o: Pos2, mouse: Pos2) -> Option<(NodeRef, bool)> {
        for r in &self.ed().node_sel {
            let Some(n) = self.node_at(*r) else { continue };
            if n.has_out() && self.w2s(o, n.hout).distance(mouse) <= 7.0 {
                return Some((*r, true));
            }
            if n.has_in() && self.w2s(o, n.hin).distance(mouse) <= 7.0 {
                return Some((*r, false));
            }
        }
        None
    }

    /// The segment of a selected Bézier shape close to `w`: ((shape, contour, segment), t).
    fn hit_segment(&self, w: Pt) -> Option<(NodeRef, f64)> {
        let tol = 6.0 / self.ed().view.zoom as f64;
        let mut best: Option<(f64, NodeRef, f64)> = None;
        for (id, cs) in self.bezier_shapes() {
            for (ci, c) in cs.iter().enumerate() {
                if let Some((seg, t, d)) = c.nearest(w) {
                    if d <= tol && best.map_or(true, |b| d < b.0) {
                        best = Some((d, (id, ci, seg), t));
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn node_at(&self, r: NodeRef) -> Option<Node> {
        match &self.scene().shape(r.0)?.kind {
            Kind::Bezier(cs) => cs.get(r.1)?.nodes.get(r.2).copied(),
            _ => None,
        }
    }

    fn contour_mut(&mut self, id: u64, ci: usize) -> Option<&mut Contour> {
        match &mut self.scene_mut().unlocked_mut(id)?.kind {
            Kind::Bezier(cs) => cs.get_mut(ci),
            _ => None,
        }
    }

    // ---- drawing ----

    /// Upload picture textures that are missing and drop those of deleted pictures.
    fn ensure_textures(&mut self, ctx: &egui::Context) {
        let mut keep = vec![];
        let mut fresh = vec![];
        for s in &self.scene().shapes {
            if let Kind::Image(im) = &s.kind {
                let key = super::image_tex_key(s.id, im);
                keep.push(key);
                if !self.ed().image_tex.contains_key(&key) {
                    // A picture larger than the graphics card can show is shown smaller (its pixels stay as they are).
                    let side = ctx.input(|i| i.max_texture_side).max(1024) as u32;
                    let small;
                    let im = if im.px_w.max(im.px_h) > side {
                        small = im.downscaled(side);
                        &small
                    } else {
                        im
                    };
                    let px: Vec<u8> = if im.invert { im.gray.iter().map(|g| 255 - g).collect() } else { im.gray.clone() };
                    let img = egui::ColorImage::from_gray([im.px_w as usize, im.px_h as usize], &px);
                    let tex = ctx.load_texture(format!("img-{}-{}", s.id, im.invert), img, egui::TextureOptions::LINEAR);
                    fresh.push((key, tex));
                }
            }
        }
        let ed = self.ed_mut();
        ed.image_tex.extend(fresh);
        ed.image_tex.retain(|k, _| keep.contains(k));
    }

    /// Outline of the automatic shape for the active tool in a `w` x `h` mm box.
    fn auto_contour(&self, w: f64, h: f64) -> Option<Contour> {
        let ed = self.ed();
        match ed.tool {
            Tool::Triangle => Some(Contour::triangle(w, h)),
            Tool::Star => Some(Contour::star(5, 0.382, w, h)),
            Tool::Polygon => Some(Contour::polygon(ed.polygon_sides, w, h)),
            Tool::Heart => Some(Contour::heart(w, h)),
            Tool::Spiral => Some(Contour::spiral(ed.spiral_turns, w, h)),
            _ => None,
        }
    }

    /// Finish the line being drawn with the pen: make it a shape on the active layer.
    fn finish_pen(&mut self, closed: bool) {
        if self.ed().pen_pts.len() >= 2 {
            self.checkpoint();
            let pts = std::mem::take(&mut self.ed_mut().pen_pts);
            let layer = self.ed().active_layer;
            let id = self.scene_mut().add(layer, Kind::Path(vec![base_core::geom::Polyline::new(pts, closed)]), Xf::IDENTITY);
            self.ed_mut().sel = vec![id];
        }
        self.ed_mut().pen_pts.clear();
    }

    // ---- editing nodes ----

    /// Make every selected shape an editable Bézier shape with its transform baked in.
    fn nodes_prepare(&mut self) {
        let todo: Vec<u64> = self
            .ed()
            .sel
            .iter()
            .copied()
            .filter(|id| {
                self.scene().shape(*id).is_some_and(|s| {
                    // Text stays live text until you convert it to curves yourself.
                    // A nesting area keeps its rectangle (it is moved and sized, never edited by nodes).
                    let editable = !s.locked && !s.nest_area && !matches!(s.kind, Kind::Image { .. } | Kind::Text(_));
                    editable && (!matches!(s.kind, Kind::Bezier(_)) || s.xf != Xf::IDENTITY)
                })
            })
            .collect();
        let only_text_or_image = !self.ed().sel.is_empty()
            && self.ed().sel.iter().all(|id| self.scene().shape(*id).is_some_and(|s| matches!(s.kind, Kind::Text(_) | Kind::Image { .. })));
        if only_text_or_image && self.said() != tr("Convert text to curves, or trace the image, to edit its nodes.") {
            self.say(tr("Convert text to curves, or trace the image, to edit its nodes.").to_string());
        }
        if todo.is_empty() {
            return;
        }
        self.checkpoint();
        for id in todo {
            if let Some(s) = self.scene_mut().unlocked_mut(id) {
                s.to_bezier();
            }
        }
        self.ed_mut().node_sel.clear();
    }

    /// Switch to the node tool for the selected shapes.
    fn start_node_edit(&mut self) {
        if self.ed().sel.is_empty() {
            self.say(tr("Select a shape first, then edit its nodes.").to_string());
            return;
        }
        let ed = self.ed_mut();
        ed.tool = Tool::Node;
        ed.pen_pts.clear();
    }

    /// Selected nodes grouped per contour, highest index first (safe for removals).
    fn sel_sorted(&self) -> Vec<NodeRef> {
        let mut v = self.ed().node_sel.clone();
        v.sort_by(|a, b| (b.0, b.1, b.2).cmp(&(a.0, a.1, a.2)));
        v.dedup();
        v
    }

    fn delete_nodes(&mut self) {
        if self.ed().node_sel.is_empty() {
            return;
        }
        self.checkpoint();
        for (id, ci, ni) in self.sel_sorted() {
            if let Some(c) = self.contour_mut(id, ci) {
                c.remove_node(ni);
            }
        }
        // Drop contours that no longer make sense, and shapes that became empty.
        for s in &mut self.scene_mut().shapes {
            if let Kind::Bezier(cs) = &mut s.kind {
                cs.retain(|c| c.nodes.len() >= 2);
            }
        }
        self.scene_mut().shapes.retain(|s| !matches!(&s.kind, Kind::Bezier(cs) if cs.is_empty()));
        let gone: Vec<u64> = self.ed().sel.iter().copied().filter(|id| self.scene().shape(*id).is_none()).collect();
        let ed = self.ed_mut();
        ed.sel.retain(|id| !gone.contains(id));
        ed.node_sel.clear();
        ed.active_seg = None;
        self.touch();
    }

    fn nodes_smooth(&mut self, smooth: bool) {
        if self.ed().node_sel.is_empty() {
            return;
        }
        self.checkpoint();
        for (id, ci, ni) in self.ed().node_sel.clone() {
            if let Some(c) = self.contour_mut(id, ci) {
                if ni < c.nodes.len() {
                    if smooth {
                        c.make_smooth(ni);
                    } else {
                        c.make_corner(ni);
                    }
                }
            }
        }
        self.touch();
    }

    /// Turn the segment after each selected node (or the clicked segment) into a line or a curve.
    fn segments_set(&mut self, curve: bool) {
        let mut segs: Vec<NodeRef> = self.ed().node_sel.clone();
        if let Some(s) = self.ed().active_seg {
            segs.push(s);
        }
        if segs.is_empty() {
            return;
        }
        self.checkpoint();
        for (id, ci, si) in segs {
            if let Some(c) = self.contour_mut(id, ci) {
                if si < c.seg_count() {
                    if curve {
                        c.segment_to_curve(si);
                    } else {
                        c.segment_to_line(si);
                    }
                }
            }
        }
        self.touch();
    }

    /// Insert a node on the clicked segment, or at the middle of the segment after each selected node.
    fn nodes_insert(&mut self, at: Option<(NodeRef, f64)>) {
        self.checkpoint();
        match at {
            Some(((id, ci, si), t)) => {
                if let Some(c) = self.contour_mut(id, ci) {
                    if si < c.seg_count() {
                        let ni = c.insert_node(si, t);
                        self.ed_mut().node_sel = vec![(id, ci, ni)];
                    }
                }
            }
            None => {
                let mut sel = self.sel_sorted();
                sel.retain(|(id, ci, ni)| self.contour_mut(*id, *ci).is_some_and(|c| *ni < c.seg_count()));
                let mut fresh = vec![];
                for (id, ci, si) in sel {
                    if let Some(c) = self.contour_mut(id, ci) {
                        let ni = c.insert_node(si, 0.5);
                        fresh.push((id, ci, ni));
                    }
                }
                self.ed_mut().node_sel = fresh;
            }
        }
        self.ed_mut().active_seg = None;
        self.touch();
    }

    /// Break the path at the selected node: a closed path opens there, an open one is cut in two (B).
    fn nodes_break(&mut self) {
        let Some(&(id, ci, ni)) = self.ed().node_sel.first() else { return };
        let Some(mut c) = self.contour_mut(id, ci).cloned() else { return };
        let was_closed = c.closed;
        let tail = base_core::join::break_at(&mut c, ni);
        if !was_closed && tail.is_none() {
            self.say(tr("An end of a path has nothing to break.").to_string());
            return;
        }
        self.checkpoint();
        if let Some(Kind::Bezier(cs)) = self.scene_mut().unlocked_mut(id).map(|s| &mut s.kind) {
            cs[ci] = c;
            if let Some(t) = tail {
                cs.push(t);
            }
        }
        self.ed_mut().node_sel.clear();
        self.touch();
    }

    /// After a single node was dragged: dropped onto another node of the selected shapes, the two become one. The other end of its
    /// path closes the path, a neighbour merges with it, an end of another open path joins the two paths. `tol` is in mm. True when
    /// something was joined.
    fn join_dropped_node(&mut self, (id, ci, ni): NodeRef, tol: f64) -> bool {
        let Some(p) = self.node_at((id, ci, ni)).map(|n| n.p) else { return false };
        // The nearest other node within reach; the ends of paths first.
        let mut best: Option<(NodeRef, f64, bool)> = None;
        for (sid, cs) in self.bezier_shapes() {
            for (cj, c) in cs.iter().enumerate() {
                for (nj, n) in c.nodes.iter().enumerate() {
                    if (sid, cj, nj) == (id, ci, ni) {
                        continue;
                    }
                    let d = n.p.dist(p);
                    let end = !c.closed && (nj == 0 || nj + 1 == c.nodes.len());
                    if d <= tol && best.is_none_or(|(_, bd, be)| (end && !be) || (end == be && d < bd)) {
                        best = Some(((sid, cj, nj), d, end));
                    }
                }
            }
        }
        let Some(((tid, tci, tni), _, _)) = best else { return false };
        if (tid, tci) == (id, ci) {
            let Some(mut c) = self.contour_mut(id, ci).cloned() else { return false };
            let Some(what) = base_core::join::drop_on_same(&mut c, ni, tni) else { return false };
            if let Some(slot) = self.contour_mut(id, ci) {
                *slot = c;
            }
            self.say(tr(match what {
                base_core::join::Dropped::Closed => "The path was closed.",
                base_core::join::Dropped::Merged => "The two nodes are one now.",
            }).to_string());
        } else {
            let (Some(a), Some(b)) = (self.contour_mut(id, ci).cloned(), self.contour_mut(tid, tci).cloned()) else { return false };
            let Some(joined) = base_core::join::drop_on_other(&a, ni, &b, tni) else { return false };
            if let Some(slot) = self.contour_mut(id, ci) {
                *slot = joined;
            }
            // The other path is part of this one now.
            if let Some(Kind::Bezier(cs)) = self.scene_mut().unlocked_mut(tid).map(|s| &mut s.kind) {
                cs.remove(tci);
            }
            self.scene_mut().shapes.retain(|s| !matches!(&s.kind, Kind::Bezier(cs) if cs.is_empty()));
            let gone: Vec<u64> = self.ed().sel.iter().copied().filter(|i| self.scene().shape(*i).is_none()).collect();
            self.ed_mut().sel.retain(|i| !gone.contains(i));
            self.say(tr("The two paths are one now.").to_string());
        }
        let ed = self.ed_mut();
        ed.node_sel.clear();
        ed.active_seg = None;
        self.touch();
        true
    }

    /// Round the selected nodes (node tool) with `radius` mm.
    fn round_selected_nodes(&mut self, radius: f64) {
        if self.ed().node_sel.is_empty() || radius <= 0.0 {
            return;
        }
        self.checkpoint();
        let mut by_contour: std::collections::BTreeMap<(u64, usize), std::collections::HashSet<usize>> = Default::default();
        for (id, ci, ni) in &self.ed().node_sel {
            by_contour.entry((*id, *ci)).or_default().insert(*ni);
        }
        let mut total = 0;
        for ((id, ci), only) in by_contour {
            if let Some(c) = self.contour_mut(id, ci) {
                let (rounded, n) = base_core::round::round_contour(c, radius, Some(&only));
                *c = rounded;
                total += n;
            }
        }
        let ed = self.ed_mut();
        ed.node_sel.clear();
        ed.active_seg = None;
        if total == 0 {
            self.drop_checkpoint();
            self.say(tr("There are no corners to round.").to_string());
        } else {
            self.say(trf("Rounded {} corner(s).", &[&total]));
        }
    }

    /// The buttons of the node-editing bar (also the menu of a right click on a node); true when one was used. A button with a key shows it after its name ("Break (B)"); the keys are `node_keys`.
    fn node_bar(&mut self, ui: &mut egui::Ui) -> bool {
        let mut ran = false;
        let has_nodes = !self.ed().node_sel.is_empty();
        let has_seg = has_nodes || self.ed().active_seg.is_some();
        let named = |text: &'static str, key: &str| format!("{} ({key})", tr(text));
        if ui.add_enabled(has_nodes, egui::Button::new(named("Corner", "C"))).on_hover_text(tr("Make the selected nodes corners")).clicked() {
            ran = true;
            self.nodes_smooth(false);
        }
        if ui.add_enabled(has_nodes, egui::Button::new(named("Smooth", "G"))).on_hover_text(tr("Make the selected nodes smooth")).clicked() {
            ran = true;
            self.nodes_smooth(true);
        }
        if ui.add_enabled(has_seg, egui::Button::new(named("To line", "L"))).on_hover_text(tr("Make the segment after each selected node straight")).clicked() {
            ran = true;
            self.segments_set(false);
        }
        if ui.add_enabled(has_seg, egui::Button::new(named("To curve", "S"))).on_hover_text(tr("Make the segment after each selected node a curve")).clicked() {
            ran = true;
            self.segments_set(true);
        }
        if ui.add_enabled(has_seg, egui::Button::new(named("Add node", "I"))).on_hover_text(tr("Insert a node (or double-click a segment)")).clicked() {
            ran = true;
            let at = self.ed().active_seg.map(|s| (s, 0.5));
            self.nodes_insert(at);
        }
        if self.delete_button(ui, has_nodes, &named("Delete node", "D")).on_hover_text(tr("Delete node")).clicked() {
            ran = true;
            self.delete_nodes();
        }
        // The radius follows the button that uses it.
        if ui.add_enabled(has_nodes, egui::Button::new(named("Round", "R"))).on_hover_text(tr("Round the selected corners with this radius")).clicked() {
            ran = true;
            let r = self.ed().fillet_radius;
            self.round_selected_nodes(r);
        }
        ui.add(egui::DragValue::new(&mut self.ed_mut().fillet_radius).range(0.05..=500.0).speed(0.1).unit(" mm")).on_hover_text(tr("Radius for rounding"));
        if ui.add_enabled(has_nodes, egui::Button::new(named("Break", "B"))).on_hover_text(tr("Break the path at the selected node: a closed one opens there, an open one is cut in two")).clicked() {
            ran = true;
            self.nodes_break();
        }
        ran
    }

}

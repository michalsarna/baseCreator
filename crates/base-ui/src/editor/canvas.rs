//! The work-area canvas: drawing the scene, the tools, selection, dragging, node overlays and the rulers.
//!
//! Everything that belongs to the application (the machine's bed, no-go zones, camera overlays, previews, menus)
//! is drawn or handled by the hooks of `EditorHost`; the defaults do nothing.
use super::off_bed::Place;
use super::{fit_region, fit_view, handle_pts, nice_step, Drag, EditorHost, NodeRef, Tool};
use crate::theme;
use base_core::bezier::Node;
use base_core::geom::{Polyline, Pt, Rect, Xf};
use base_core::scene::Kind;
use egui::{Color32, CursorIcon, PointerButton, Pos2, Sense, Stroke};

/// What the canvas hands to the hooks that draw: the painter (clipped to the canvas), the canvas rectangle on the
/// screen, its top-left corner `origin` (for `w2s` and `s2w`) and the work area (the "bed") on the screen.
pub struct CanvasView<'a> {
    pub painter: &'a egui::Painter,
    pub rect: egui::Rect,
    pub origin: Pos2,
    pub bed: egui::Rect,
}

/// The canvas. Implemented for every `EditorHost`.
pub trait EditorCanvas: EditorHost {
    fn canvas(&mut self, ui: &mut egui::Ui) {
        super::EditorBackground::background_tick(self, &ui.ctx().clone());
        // A protected drawing opened with the open password: only looking (the view tools), nothing selected, nothing pasted.
        if self.ed().locked {
            let ed = self.ed_mut();
            if !matches!(ed.tool, super::Tool::Pan | super::Tool::Zoom | super::Tool::ZoomOut | super::Tool::Measure) {
                ed.tool = super::Tool::Pan;
            }
            ed.sel.clear();
            ed.node_sel.clear();
            ed.ghost_sel.clear();
        }
        // Ctrl/Cmd+V over the drawing: the window system hands it over as a paste of text or of a picture, not as the key. A
        // picture opens the import window; otherwise the copied shapes come (or a picture the clipboard got some other way).
        if !ui.ctx().egui_wants_keyboard_input() && self.ed().img_dlg.is_none() && !self.ed().locked {
            let pasted = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::PasteImage(img) => Some(Some(img.clone())),
                    egui::Event::Paste(_) => Some(None),
                    _ => None,
                })
            });
            match pasted {
                Some(Some(img)) => {
                    let rgba: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
                    super::EditorCommands::paste_picture(self, img.resolution()[0] as u32, img.resolution()[1] as u32, &rgba);
                }
                Some(None) => super::EditorCommands::paste(self),
                None => {}
            }
        }
        let avail = ui.available_size();
        let (resp, painter) = ui.allocate_painter(avail, Sense::click_and_drag());
        let rect = resp.rect;
        let o = rect.min;
        let (bw, bh) = self.work_size();
        super::bend_ui::settle(self, ui.ctx());
        super::round_ui::settle(self, ui.ctx());
        super::text_edit::settle(self);
        base_core::outline_cache::enable();

        self.ed_mut().canvas_avail = (rect.width(), rect.height());
        self.ed_mut().canvas_origin = rect.min;
        // Fit everything on the page once, on request.
        if self.ed().fit_all_req && rect.width() > 50.0 {
            self.ed_mut().fit_all_req = false;
            let all: Vec<u64> = self.scene().shapes.iter().filter(|s| self.layer_visible(s.layer)).map(|s| s.id).collect();
            let (min, size) = match self.scene().bounds_of(&all) {
                Some(b) => ((b.min.x, b.min.y), (b.width().max(1.0), b.height().max(1.0))),
                None => ((0.0, 0.0), (bw, bh)),
            };
            let (z, pan) = fit_region((rect.width(), rect.height()), min, size, 50.0);
            self.ed_mut().view.zoom = z;
            self.ed_mut().view.pan = pan;
            self.ed_mut().view.need_fit = false;
            self.ed_mut().view.auto_fit = false;
        }
        // Fit on request, and keep fitting while the window or the panels are resized.
        if (self.ed().view.need_fit || self.ed().view.auto_fit) && rect.width() > 50.0 {
            let (z, pan) = fit_view((rect.width(), rect.height()), (bw, bh), 50.0);
            self.ed_mut().view.zoom = z;
            self.ed_mut().view.pan = pan;
            self.ed_mut().view.need_fit = false;
        }

        // ---- zoom / pan ----
        if resp.hovered() {
            let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
            let f = (scroll * 0.0015).exp() * pinch;
            if (f - 1.0).abs() > 1e-4 {
                if let Some(m) = resp.hover_pos() {
                    let before = self.s2w(o, m);
                    self.ed_mut().view.zoom = (self.ed().view.zoom * f).clamp(super::MIN_ZOOM, super::MAX_ZOOM);
                    let after = self.w2s(o, before);
                    self.ed_mut().view.pan += m - after;
                    self.ed_mut().view.auto_fit = false;
                }
            }
        }
        // The middle or the right button dragged moves the view anywhere on the canvas, on the work area or beside it (a right click
        // that does not move still opens the menu); so does the left one with the Pan tool.
        if resp.dragged_by(PointerButton::Middle) || resp.dragged_by(PointerButton::Secondary) || (self.ed().tool == Tool::Pan && resp.dragged_by(PointerButton::Primary)) {
            self.ed_mut().view.pan += resp.drag_delta();
            self.ed_mut().view.auto_fit = false;
        }
        self.ed_mut().cursor_mm = resp.hover_pos().map(|m| self.s2w(o, m));

        // ---- background, bed, grid ----
        painter.rect_filled(rect, 0.0, self.workspace_fill());
        let bed = egui::Rect::from_min_max(self.w2s(o, Pt::new(0.0, 0.0)), self.w2s(o, Pt::new(bw, bh)));
        painter.rect_filled(bed.translate(egui::vec2(3.0, 3.0)), 0.0, Color32::from_black_alpha(25));
        painter.rect_filled(bed, 0.0, self.bed_fill());
        let painter = painter.with_clip_rect(rect);
        {
            let gp = &self.ed().grid_prefs;
            let z = self.ed().view.zoom as f64;
            // What of the work area is in sight: zoomed in far it is a million pixels wide.
            let seen = bed.intersect(rect.expand(4.0));
            // The grid goes through the zero of the machine.
            let zero = self.work_axes().zero();
            let lines = |step: f64, color: [u8; 4], width: f32| {
                // Skip grids so dense that the lines would merge into a tint.
                if step * z < 2.5 || step <= 0.0 {
                    return;
                }
                let st = Stroke::new(width, Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]));
                let mut x = super::WorkAxes::first_line(zero.x, step);
                while x <= bw {
                    let sx = self.w2s(o, Pt::new(x, 0.0)).x;
                    if seen.x_range().contains(sx) {
                        painter.line_segment([Pos2::new(sx, seen.min.y), Pos2::new(sx, seen.max.y)], st);
                    }
                    x += step;
                }
                let mut y = super::WorkAxes::first_line(zero.y, step);
                while y <= bh {
                    let sy = self.w2s(o, Pt::new(0.0, y)).y;
                    if seen.y_range().contains(sy) {
                        painter.line_segment([Pos2::new(seen.min.x, sy), Pos2::new(seen.max.x, sy)], st);
                    }
                    y += step;
                }
            };
            // The secondary grid only close up: further away its lines would fill the sheet.
            if gp.minor_on && super::minor_grid_seen(self.ed().view.zoom) {
                lines(self.ed().minor_step(), gp.minor_color, 0.6);
            }
            if self.ed().show_grid {
                lines(self.ed().grid, gp.main_color, 1.0);
            }
        }
        painter.rect_stroke(bed, 0.0, Stroke::new(1.0, Color32::from_gray(0x99)), egui::StrokeKind::Outside);
        let view = CanvasView { painter: &painter, rect, origin: o, bed };
        super::EditorBackground::paint_background(self, &view);
        self.paint_work_area(&view);

        self.paint_under_shapes(&view);
        super::nest_area::paint(self, &painter, o);

        // ---- shapes ----
        let dim_pictures = self.dim_pictures();
        let ctx2 = ui.ctx().clone();
        self.ensure_textures(&ctx2);
        for s in &self.scene().shapes {
            let Kind::Image(im) = &s.kind else { continue };
            if !self.layer_visible(s.layer) {
                continue;
            }
            if let Some(tex) = self.ed().image_tex.get(&super::image_tex_key(s.id, im)) {
                let corners = [Pt::new(0.0, 0.0), Pt::new(im.w, 0.0), Pt::new(im.w, im.h), Pt::new(0.0, im.h)];
                let uv = [egui::pos2(0.0, 0.0), egui::pos2(1.0, 0.0), egui::pos2(1.0, 1.0), egui::pos2(0.0, 1.0)];
                let tint = Color32::from_white_alpha(if dim_pictures { 70 } else { 255 });
                if let Some(mesh) = super::bend_ui::picture_mesh(self, o, s, tex.id(), tint) {
                    painter.add(egui::Shape::mesh(mesh));
                    continue;
                }
                let mut mesh = egui::Mesh::with_texture(tex.id());
                for (c, t) in corners.iter().zip(uv) {
                    mesh.vertices.push(egui::epaint::Vertex { pos: self.w2s(o, s.xf.apply(*c)), uv: t, color: tint });
                }
                mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                painter.add(egui::Shape::mesh(mesh));
            }
        }
        // The shapes through `Lines`: few shapes for many outlines (a traced picture has thousands), what is out of sight left out,
        // and a sharp turn back is not a joint whose mitre made a long spike.
        let mut lines = crate::lines::Lines::new(rect);
        // The shapes across the edge of the work area, once for each side of it: a colour that is not seen beside it is another there.
        let mut off = super::off_bed::OffBed::new(self.workspace_fill(), (bw, bh), bed);
        let (mut across_on, mut across_off) = (crate::lines::Lines::new(rect), crate::lines::Lines::new(rect));
        // While an arc or a radius is being chosen, the selection is drawn as it will be.
        let mut bent = super::bend_ui::preview(self);
        bent.extend(super::round_ui::preview(self));
        let mut pts: Vec<Pos2> = vec![];
        for s in self.scene().shapes.iter().map(|s| bent.get(&s.id).unwrap_or(s)) {
            let Some(c) = self.shape_color(s.layer) else { continue };
            // A nesting area is never made: dashed, in a colour of its own, not that of its layer.
            let c = if s.nest_area { super::nest_area::AREA_INK } else { c };
            let width = self.ed().grid_prefs.line_width;
            let place = off.place(s, c);
            let st = Stroke::new(width, if let Place::Beside(out) = place { out } else { c });
            let dashed = s.nest_area || self.shape_dashed(s);
            let mut draw = |p: &base_core::geom::Polyline, xf: &Xf| {
                pts.clear();
                pts.extend(p.pts.iter().map(|q| self.w2s(o, xf.apply(*q))));
                if pts.len() < 2 {
                    return;
                }
                let add = |lines: &mut crate::lines::Lines, st: Stroke| {
                    lines.add_path(&pts, st, dashed);
                    if p.closed {
                        lines.add(pts[pts.len() - 1], pts[0], st, dashed);
                    }
                };
                if let Place::Across(out) = place {
                    add(&mut across_on, st);
                    add(&mut across_off, Stroke::new(width, out));
                } else {
                    add(&mut lines, st);
                }
            };
            match base_core::outline_cache::of(s).filter(|_| self.ed().view.zoom <= super::FINE_ZOOM) {
                Some(outline) => outline.polys.iter().for_each(|p| draw(p, &s.xf)),
                None => self.drawn_polys(s).iter().for_each(|p| draw(p, &Xf::IDENTITY)),
            }
        }
        lines.paint(&painter);
        let (on, beside) = (across_on.shapes(), across_off.shapes());
        if !on.is_empty() {
            off.on(&painter).extend(on);
            off.around(&painter).iter().for_each(|p| p.extend(beside.iter().cloned()));
        }
        self.paint_over_shapes(&view);
        if self.ed().show_dims {
            let shapes = self.scene().shapes.iter().filter(|s| self.layer_visible(s.layer));
            let f = crate::dims::Features::of(shapes, &|p| p);
            let to = |p: Pt| self.w2s(o, p);
            let st = crate::dims::DimStyle::on(self.bed_fill()).in_units(self.units(), self.machine_units());
            crate::dims::drawing(&painter, &to, &f, None, &st);
        }

        // Padlock on locked objects.
        let locked: Vec<Pt> = self.scene().shapes.iter().filter(|s| s.locked && self.layer_visible(s.layer)).filter_map(|s| s.bounds()).map(|b| Pt::new(b.max.x, b.min.y)).collect();
        for p in locked {
            let p = self.w2s(o, p);
            self.paint_lock(ui, egui::Rect::from_center_size(p + egui::vec2(-8.0, 8.0), egui::vec2(14.0, 14.0)));
        }
        // ---- selection ----
        if self.ed().sel.is_empty() || self.ed().tool != Tool::Select {
            self.ed_mut().rotate_mode = false;
        }
        let bent_box = bent.values().filter_map(|s| s.bounds()).reduce(Rect::union);
        if let Some(b) = bent_box.or_else(|| self.sel_bounds()) {
            let sr = egui::Rect::from_min_max(self.w2s(o, b.min), self.w2s(o, b.max));
            // Red while the handles resize, blue while they turn and slant.
            let ink = if self.ed().rotate_mode { Color32::from_rgb(0x2f, 0x7f, 0xe8) } else { Color32::from_rgb(0xe0, 0x30, 0x30) };
            painter.rect_stroke(sr, 0.0, Stroke::new(1.0, ink), egui::StrokeKind::Outside);
            // With several objects selected, each one has a thin dashed frame of its own, so it is seen what is in the selection.
            if self.ed().sel.len() > 1 && bent_box.is_none() {
                let thin = Stroke::new(1.0, ink.gamma_multiply(0.75));
                let sel: std::collections::HashSet<u64> = self.ed().sel.iter().copied().collect();
                let frames: Vec<[Pos2; 5]> = self.scene().shapes.iter().filter(|s| sel.contains(&s.id)).filter_map(|s| s.bounds()).map(|b| {
                    let r = egui::Rect::from_min_max(self.w2s(o, b.min), self.w2s(o, b.max)).expand(2.0);
                    [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()]
                }).collect();
                if crate::lines::few_dashes(rect, frames.iter().map(|f| &f[..]), 4.0, 3.0) {
                    frames.iter().for_each(|f| painter.extend(crate::lines::dashed(rect, f, thin, 4.0, 3.0)));
                } else {
                    let thin = Stroke::new(1.0, ink.gamma_multiply(0.35));
                    let mut lines = crate::lines::Lines::new(rect);
                    frames.iter().for_each(|f| lines.add_path(f, thin, false));
                    lines.paint(&painter);
                }
            }
            let free = |id: &u64| self.scene().shape(*id).is_some_and(|s| !s.locked);
            let all_locked = !self.ed().sel.iter().any(free);
            if self.ed().tool == Tool::Select && !all_locked && bent_box.is_none() {
                for (i, h) in handle_pts(&b).into_iter().enumerate() {
                    let p = self.w2s(o, h);
                    if !self.ed().rotate_mode {
                        let r = egui::Rect::from_center_size(p, egui::vec2(8.0, 8.0));
                        painter.rect_filled(r, 1.0, Color32::WHITE);
                        painter.rect_stroke(r, 1.0, Stroke::new(1.2, ink), egui::StrokeKind::Middle);
                    } else if i % 2 == 0 {
                        // Corners turn the selection: round handles.
                        painter.circle_filled(p, 5.0, Color32::WHITE);
                        painter.circle_stroke(p, 5.0, Stroke::new(1.4, ink));
                    } else {
                        // Edges slant it: diamond handles.
                        let d = 5.5;
                        let pts = vec![p + egui::vec2(0.0, -d), p + egui::vec2(d, 0.0), p + egui::vec2(0.0, d), p + egui::vec2(-d, 0.0)];
                        painter.add(egui::Shape::convex_polygon(pts, Color32::WHITE, Stroke::new(1.4, ink)));
                    }
                }
            }
        }

        // Where the handle of the arc is, once for the frame; not while something is being dragged.
        let arc_at = if self.ed().drag.is_none() { super::bend_ui::handles(self, o) } else { Default::default() };
        super::bend_ui::paint(self, &painter, o, &arc_at, resp.hover_pos());
        // The one of the corners the same way.
        let round_at = if self.ed().drag.is_none() && bent.is_empty() { super::round_ui::handle(self, o) } else { None };
        super::round_ui::paint(self, &painter, o, &round_at, resp.hover_pos());

        // The ghosts that are selected: their outline drawn strong and a dashed frame round them, in the colour of a reference.
        if !self.ed().ghost_sel.is_empty() {
            let ink = theme::accent();
            let sel = self.ed().ghost_sel.clone();
            for g in self.ghost_shapes().iter().filter(|g| sel.contains(&g.id)) {
                for p in self.drawn_polys(g) {
                    let pts: Vec<Pos2> = p.pts.iter().map(|q| self.w2s(o, *q)).collect();
                    if pts.len() >= 2 {
                        painter.add(if p.closed { egui::Shape::closed_line(pts, Stroke::new(2.0, ink)) } else { egui::Shape::line(pts, Stroke::new(2.0, ink)) });
                    }
                }
                if let Some(b) = g.bounds() {
                    let r = egui::Rect::from_min_max(self.w2s(o, b.min), self.w2s(o, b.max)).expand(3.0);
                    let c = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
                    painter.extend(crate::lines::dashed(rect, &c, Stroke::new(1.0, ink), 6.0, 3.0));
                }
            }
        }

        // ---- node overlay ----
        if self.ed().tool == Tool::Node {
            let acc = theme::accent();
            let sel_nodes = self.ed().node_sel.clone();
            for (id, cs) in self.bezier_shapes() {
                for (ci, c) in cs.iter().enumerate() {
                    for (ni, n) in c.nodes.iter().enumerate() {
                        let selected = sel_nodes.contains(&(id, ci, ni));
                        let p = self.w2s(o, n.p);
                        if selected {
                            for (has, h) in [(n.has_in(), n.hin), (n.has_out(), n.hout)] {
                                if has {
                                    let hp = self.w2s(o, h);
                                    painter.line_segment([p, hp], Stroke::new(1.0, acc));
                                    painter.circle_filled(hp, 3.5, Color32::WHITE);
                                    painter.circle_stroke(hp, 3.5, Stroke::new(1.2, acc));
                                }
                            }
                        }
                        let fill = if selected { acc } else { Color32::WHITE };
                        if n.smooth {
                            painter.circle_filled(p, 4.5, fill);
                            painter.circle_stroke(p, 4.5, Stroke::new(1.3, acc));
                        } else {
                            let r = egui::Rect::from_center_size(p, egui::vec2(8.0, 8.0));
                            painter.rect_filled(r, 1.0, fill);
                            painter.rect_stroke(r, 1.0, Stroke::new(1.3, acc), egui::StrokeKind::Middle);
                        }
                    }
                    if let Some((aid, aci, asi)) = self.ed().active_seg {
                        if aid == id && aci == ci && asi < c.seg_count() {
                            let poly: Vec<Pos2> = (0..=16).map(|k| self.w2s(o, c.point_at(asi, k as f64 / 16.0))).collect();
                            painter.add(egui::Shape::line(poly, Stroke::new(3.0, acc.gamma_multiply(0.6))));
                        }
                    }
                }
            }
        }

        // ---- interaction ----
        let mouse = resp.hover_pos();
        let hpos = resp.interact_pointer_pos().or(mouse);
        let press = if resp.drag_started() { ui.input(|i| i.pointer.press_origin()).or(hpos) } else { hpos };
        let shift = ui.input(|i| i.modifiers.shift);
        // Shift or Ctrl (Cmd on macOS) adds to the selection (and takes out what is already in it) instead of replacing it.
        let multi = shift || ui.input(|i| i.modifiers.command);
        // Right click selects what is under the pointer, then the context menu offers the usual commands.
        if resp.secondary_clicked() && self.ed().tool == Tool::Select {
            if let Some(m) = hpos {
                match self.hit_shape(self.s2w(o, m)) {
                    Some(id) if !self.ed().sel.contains(&id) => self.ed_mut().sel = self.scene().group_of(id),
                    None => self.ed_mut().sel.clear(),
                    _ => {}
                }
            }
        }
        // Right click with any other tool is a double Escape: back to the select tool (a line being drawn with the pen is finished
        // first, so it is not lost). Only the select tool has the context menu.
        // In the node tool a right click on a node or a segment opens the menu of the node bar (the node or the segment is taken
        // first); anywhere else it goes back to the select tool as with any tool.
        if resp.secondary_clicked() && self.ed().tool == Tool::Node {
            let mut on = false;
            if let Some(m) = hpos {
                let w = self.s2w(o, m);
                if let Some(nr) = self.hit_node(o, m) {
                    if !self.ed().node_sel.contains(&nr) {
                        self.ed_mut().node_sel = vec![nr];
                    }
                    self.ed_mut().active_seg = None;
                    on = true;
                } else if let Some((seg, _)) = self.hit_segment(w) {
                    self.ed_mut().active_seg = Some(seg);
                    self.ed_mut().node_sel.clear();
                    on = true;
                }
            }
            self.ed_mut().node_menu = on;
        }
        if resp.secondary_clicked() && self.ed().tool != Tool::Select && !(self.ed().tool == Tool::Node && self.ed().node_menu) {
            if self.ed().tool == Tool::Pen && self.ed().pen_pts.len() >= 2 {
                self.finish_pen(false);
            }
            let ed = self.ed_mut();
            ed.pen_pts.clear();
            ed.measure = super::Measure::default();
            ed.node_sel.clear();
            ed.sel.clear();
            ed.drag = None;
            super::select_tool(ed, Tool::Select);
            return;
        }
        if self.ed().tool == Tool::Select {
            self.canvas_context_menu(ui, &resp);
        } else if self.ed().tool == Tool::Node && self.ed().node_menu {
            let shown = resp.context_menu(|ui| {
                if self.node_bar(ui) {
                    ui.close();
                }
            });
            if shown.is_none() && !resp.secondary_clicked() {
                self.ed_mut().node_menu = false;
            }
        }
        let background_busy = super::EditorBackground::background_interact(self, &resp, o, press);
        let overlay_busy = background_busy || self.pointer_claimed(&resp, o, press, hpos);
        if !overlay_busy {
        match self.ed().tool {
            Tool::Select => {
                // Double-clicking a shape opens it in the node tool, a text to type in it (not a picture); the handle of an arc takes that arc away.
                let arc = press.and_then(|m| super::bend_ui::hit(&arc_at, m));
                if let Some(side) = arc.filter(|_| resp.double_clicked()) {
                    super::bend_ui::straight(self, side);
                } else if resp.double_clicked() && press.is_some_and(|m| super::round_ui::hit(&round_at, m)) {
                    super::round_ui::sharp(self);
                } else if resp.double_clicked() {
                    if let Some(m) = hpos {
                        let w = self.s2w(o, m);
                        let hit = self.hit_shape(w);
                        // A text is typed in where it lies, also when the click went between its letters.
                        let is_text = |id: &u64| self.scene().shape(*id).is_some_and(|s| matches!(s.kind, Kind::Text(_)));
                        if let Some(id) = hit.map_or_else(|| super::text_edit::text_at(self, w), |id| Some(id).filter(is_text)) {
                            super::text_edit::open_at(self, ui.ctx(), id, w);
                        } else if let Some(id) = hit {
                            let editable = self.scene().shape(id).is_some_and(|s| !s.locked && !matches!(s.kind, Kind::Text(_) | Kind::Image(_)));
                            if editable {
                                // A shape picked inside its group (in the tree of the groups) is opened alone.
                                if !self.ed().sel.contains(&id) {
                                    self.ed_mut().sel = self.scene().group_of(id);
                                }
                                self.ed_mut().node_sel.clear();
                                self.ed_mut().tool = Tool::Node;
                            }
                        }
                    }
                }
                if let Some(m) = mouse {
                    if matches!(self.ed().drag, Some(Drag::Move { .. })) {
                        ui.ctx().set_cursor_icon(CursorIcon::Move);
                    } else if let Some(side) = super::bend_ui::hit(&arc_at, m) {
                        ui.ctx().set_cursor_icon(CursorIcon::Grab);
                        resp.clone().on_hover_text(super::bend_ui::handle_hint(side));
                    } else if super::round_ui::hit(&round_at, m) {
                        ui.ctx().set_cursor_icon(CursorIcon::Grab);
                        resp.clone().on_hover_text(super::round_ui::handle_hint());
                    } else if let Some(h) = self.hit_handle(o, m) {
                        ui.ctx().set_cursor_icon(match (self.ed().rotate_mode, h) {
                            (true, 0 | 2 | 4 | 6) => CursorIcon::Alias,
                            (true, 1 | 5) => CursorIcon::ResizeHorizontal,
                            (true, _) => CursorIcon::ResizeVertical,
                            (false, 0 | 4) => CursorIcon::ResizeNwSe,
                            (false, 2 | 6) => CursorIcon::ResizeNeSw,
                            (false, 1 | 5) => CursorIcon::ResizeVertical,
                            (false, _) => CursorIcon::ResizeHorizontal,
                        });
                    } else if self.ed().drag.is_none() && self.grab_shape(self.s2w(o, m)).is_some() {
                        ui.ctx().set_cursor_icon(CursorIcon::Move);
                    }
                }
                if resp.drag_started_by(PointerButton::Primary) {
                    if let Some(m) = press {
                        let w = self.s2w(o, m);
                        if let Some(side) = arc {
                            super::bend_ui::grab(self, o, m, side);
                        } else if let Some(k) = round_at.filter(|_| super::round_ui::hit(&round_at, m)) {
                            super::round_ui::grab(self, o, m, k);
                        } else if let Some(h) = self.hit_handle(o, m) {
                            let b = self.sel_bounds().unwrap();
                            let hp = handle_pts(&b);
                            self.checkpoint();
                            let orig = self.ed().sel.iter().filter_map(|i| self.scene().shape(*i).filter(|s| !s.locked).map(|s| (*i, s.xf))).collect();
                            self.ed_mut().drag = Some(if !self.ed().rotate_mode {
                                Drag::Scale { anchor: hp[(h + 4) % 8], grab: hp[h], handle: h, orig }
                            } else if h % 2 == 0 {
                                let centre = b.center();
                                Drag::Rotate { centre, from: (hp[h].y - centre.y).atan2(hp[h].x - centre.x), orig }
                            } else {
                                // Top and bottom edges slant sideways, left and right edges slant up and down.
                                Drag::Skew { horizontal: h % 4 == 1, anchor: hp[(h + 4) % 8], grab: hp[h], orig }
                            });
                        } else if let Some(id) = self.grab_shape(w) {
                            if !self.ed().sel.contains(&id) {
                                if !multi {
                                    self.ed_mut().sel.clear();
                                }
                                for m in self.scene().group_of(id) {
                                    if !self.ed().sel.contains(&m) {
                                        self.ed_mut().sel.push(m);
                                    }
                                }
                            }
                            self.checkpoint();
                            let orig = self.ed().sel.iter().filter_map(|i| self.scene().shape(*i).filter(|s| !s.locked).map(|s| (*i, s.xf))).collect();
                            self.ed_mut().drag = Some(Drag::Move { start: w, orig });
                        } else if let Some(g) = self.ghost_line(w) {
                            // A ghost is never moved: dragging it only selects it, as a reference.
                            pick_ghost(self.ed_mut(), g, multi);
                        } else {
                            if !multi {
                                self.ed_mut().sel.clear();
                                self.ed_mut().ghost_sel.clear();
                            }
                            self.ed_mut().drag = Some(Drag::Marquee { start: w });
                        }
                    }
                } else if resp.clicked() && arc.is_some() {
                    // Only a drag bends; a click on the handle keeps the selection.
                } else if resp.clicked() && hpos.is_some_and(|m| self.hit_handle(o, m).is_some()) {
                    // A click on a handle swaps between resizing and turning / slanting.
                    self.ed_mut().rotate_mode = !self.ed().rotate_mode;
                } else if resp.clicked() {
                    if let Some(m) = hpos {
                        let hit = self.hit_shape(self.s2w(o, m));
                        match hit {
                            Some(id) if multi => {
                                let members = self.scene().group_of(id);
                                if self.ed().sel.contains(&id) {
                                    self.ed_mut().sel.retain(|x| !members.contains(x));
                                } else {
                                    // A part of the group may be selected already.
                                    for m in members {
                                        if !self.ed().sel.contains(&m) {
                                            self.ed_mut().sel.push(m);
                                        }
                                    }
                                }
                            }
                            Some(id) => {
                                let mut group = self.scene().group_of(id);
                                let mut sel = self.ed().sel.clone();
                                group.sort_unstable();
                                sel.sort_unstable();
                                // One group or one shape picked inside the group (in the tree of the groups) stays picked.
                                let part = sel.binary_search(&id).is_ok() && super::commands::selection_units(self).len() == 1;
                                if group == sel || part {
                                    // A click on the selected object itself (its line) swaps the handles, as a click on a handle does.
                                    self.ed_mut().rotate_mode = !self.ed().rotate_mode;
                                } else {
                                    self.ed_mut().sel = group;
                                }
                                self.ed_mut().ghost_sel.clear();
                            }
                            None => match self.hit_ghost(self.s2w(o, m)) {
                                Some(g) => pick_ghost(self.ed_mut(), g, multi),
                                None => {
                                    self.ed_mut().sel.clear();
                                    self.ed_mut().ghost_sel.clear();
                                    let w = self.s2w(o, m);
                                    self.click_empty(w);
                                }
                            },
                        }
                    }
                }
            }
            Tool::Node => {
                self.nodes_prepare();
                if let Some(m) = mouse {
                    if self.hit_node_handle(o, m).is_some() || self.hit_node(o, m).is_some() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                }
                if resp.drag_started_by(PointerButton::Primary) {
                    if let Some(m) = press {
                        let w = self.s2w(o, m);
                        if let Some((nr, out)) = self.hit_node_handle(o, m) {
                            self.checkpoint();
                            self.ed_mut().drag = Some(Drag::HandleMove { node: nr, out });
                        } else if let Some(nr) = self.hit_node(o, m) {
                            if !self.ed().node_sel.contains(&nr) {
                                if !multi {
                                    self.ed_mut().node_sel.clear();
                                }
                                self.ed_mut().node_sel.push(nr);
                            }
                            self.ed_mut().active_seg = None;
                            self.checkpoint();
                            let orig: Vec<(NodeRef, Node)> = self.ed().node_sel.iter().filter_map(|r| self.node_at(*r).map(|n| (*r, n))).collect();
                            self.ed_mut().drag = Some(Drag::NodeMove { start: w, orig });
                        } else {
                            if !multi {
                                self.ed_mut().node_sel.clear();
                            }
                            self.ed_mut().active_seg = None;
                            self.ed_mut().drag = Some(Drag::NodeMarquee { start: w });
                        }
                    }
                } else if resp.double_clicked() {
                    if let Some(m) = hpos {
                        if let Some((seg, t)) = self.hit_segment(self.s2w(o, m)) {
                            self.nodes_insert(Some((seg, t)));
                        }
                    }
                } else if resp.clicked() {
                    if let Some(m) = hpos {
                        let w = self.s2w(o, m);
                        if let Some(nr) = self.hit_node(o, m) {
                            if multi {
                                if let Some(i) = self.ed().node_sel.iter().position(|x| *x == nr) {
                                    self.ed_mut().node_sel.remove(i);
                                } else {
                                    self.ed_mut().node_sel.push(nr);
                                }
                            } else {
                                self.ed_mut().node_sel = vec![nr];
                            }
                            self.ed_mut().active_seg = None;
                        } else if let Some((seg, _)) = self.hit_segment(w) {
                            self.ed_mut().active_seg = Some(seg);
                            self.ed_mut().node_sel.clear();
                        } else if let Some(id) = self.hit_shape(w) {
                            self.ed_mut().sel = vec![id];
                            self.ed_mut().node_sel.clear();
                            self.ed_mut().active_seg = None;
                        } else {
                            self.ed_mut().sel.clear();
                            self.ed_mut().node_sel.clear();
                            self.ed_mut().active_seg = None;
                        }
                    }
                }
            }
            Tool::Text => {
                ui.ctx().set_cursor_icon(CursorIcon::Text);
                super::text_edit::mouse(self, ui.ctx(), &resp, o, press, hpos);
            }
            Tool::Rect | Tool::Ellipse | Tool::Triangle | Tool::Star | Tool::Polygon | Tool::Heart | Tool::Spiral | Tool::Line => {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                if resp.drag_started_by(PointerButton::Primary) {
                    if let Some(m) = press {
                        // Starting another polygon or spiral brings the small window back.
                        self.ed_mut().show_shape_popup = matches!(self.ed().tool, Tool::Polygon | Tool::Spiral);
                        self.ed_mut().drag = Some(Drag::Create { start: self.snapped(self.s2w(o, m)) });
                    }
                }
            }
            Tool::Pen => {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                if resp.clicked_by(PointerButton::Primary) {
                    if let Some(m) = hpos {
                        let w = self.s2w(o, m);
                        let p = self.snapped(w);
                        let p = self.ed().pen_pts.last().map_or(p, |last| super::keep_straight(*last, w, p, shift));
                        let close = self.ed().pen_pts.len() >= 3 && self.w2s(o, self.ed().pen_pts[0]).distance(m) < 9.0;
                        if close {
                            self.finish_pen(true);
                        } else {
                            self.ed_mut().pen_pts.push(p);
                        }
                    }
                }
                if resp.double_clicked() {
                    self.ed_mut().pen_pts.pop();
                    self.finish_pen(false);
                }
                if resp.secondary_clicked() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.finish_pen(false);
                }
            }
            Tool::Zoom | Tool::ZoomOut => {
                // Zoom in clicks in, zoom out clicks out; Shift swaps them.
                let out = (self.ed().tool == Tool::ZoomOut) != shift;
                ui.ctx().set_cursor_icon(if out { CursorIcon::ZoomOut } else { CursorIcon::ZoomIn });
                if resp.clicked() {
                    if let Some(m) = hpos {
                        let f = if out { 0.5 } else { 2.0 };
                        let before = self.s2w(o, m);
                        self.ed_mut().view.zoom = (self.ed().view.zoom * f).clamp(super::MIN_ZOOM, super::MAX_ZOOM);
                        let after = self.w2s(o, before);
                        self.ed_mut().view.pan += m - after;
                        self.ed_mut().view.auto_fit = false;
                    }
                }
            }
            Tool::Pan => ui.ctx().set_cursor_icon(if resp.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab }),
            Tool::Measure => {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                if resp.drag_started_by(PointerButton::Primary) {
                    if let Some(m) = press {
                        let a = self.measure_point(o, m);
                        self.ed_mut().measure = super::Measure { a: Some(a), dragging: true, ..Default::default() };
                    }
                } else if resp.drag_stopped_by(PointerButton::Primary) && self.ed().measure.dragging {
                    let b = hpos.map(|m| self.measure_point(o, m));
                    let ms = &mut self.ed_mut().measure;
                    ms.b = b;
                    ms.dragging = false;
                } else if resp.clicked() {
                    if let Some(m) = hpos {
                        let ms = self.ed().measure.clone();
                        if ms.a.is_some() && ms.b.is_none() && !ms.dragging {
                            // The second click ends the line.
                            let b = self.measure_point(o, m);
                            self.ed_mut().measure.b = Some(b);
                        } else if let Some(found) = self.measure_pick(o, m) {
                            self.ed_mut().measure = found;
                        } else {
                            let a = self.measure_point(o, m);
                            self.ed_mut().measure = super::Measure { a: Some(a), ..Default::default() };
                        }
                    }
                }
            }
        }
        }

        super::text_edit::run(self, ui, &painter, o);

        // drag update
        if resp.dragged_by(PointerButton::Primary) {
            let drag = self.ed().drag.clone();
            if let (Some(m), Some(d)) = (hpos, drag.as_ref()) {
                let w = self.s2w(o, m);
                match d {
                    Drag::Move { start, orig } => {
                        let (mut dx, mut dy) = (w.x - start.x, w.y - start.y);
                        if self.ed().snap {
                            dx = self.ed().to_grid(dx);
                            dy = self.ed().to_grid(dy);
                        }
                        if self.ed().snap_objects {
                            // Where the selection would be, against the other objects: lines within a few pixels join.
                            let ids: Vec<u64> = orig.iter().map(|(id, _)| *id).collect();
                            if self.ed().snap_targets.is_none() {
                                let mut others: Vec<Rect> = self.scene().shapes.iter().filter(|s| !ids.contains(&s.id) && self.layer_visible(s.layer)).filter_map(|s| s.bounds()).collect();
                                // The ghosts of the other side are there to be lined up with.
                                others.extend(self.ghost_shapes().iter().filter_map(|g| g.bounds()));
                                self.ed_mut().snap_targets = Some(others);
                            }
                            self.scene_mut().set_transforms(orig, |xf| xf);
                            if let Some(b) = self.scene().bounds_of(&ids) {
                                let moved = Rect { min: Pt::new(b.min.x + dx, b.min.y + dy), max: Pt::new(b.max.x + dx, b.max.y + dy) };
                                let s = base_core::snap::snap_to_objects(moved, self.ed().snap_targets.as_deref().unwrap_or(&[]), 8.0 / self.ed().view.zoom as f64);
                                dx += s.dx;
                                dy += s.dy;
                                self.ed_mut().snap_guides = (s.guide_x, s.guide_y);
                            }
                        }
                        self.scene_mut().set_transforms(orig, |xf| xf.then(Xf::translate(dx, dy)));
                        self.touch();
                    }
                    Drag::Scale { anchor, grab, handle, orig } => {
                        let (anchor, grab, handle) = (*anchor, *grab, *handle);
                        let w = self.snapped(w);
                        let rx = if (grab.x - anchor.x).abs() > 1e-6 { (w.x - anchor.x) / (grab.x - anchor.x) } else { 1.0 };
                        let ry = if (grab.y - anchor.y).abs() > 1e-6 { (w.y - anchor.y) / (grab.y - anchor.y) } else { 1.0 };
                        let (mut sx, mut sy) = match handle {
                            1 | 5 => (1.0, ry),
                            3 | 7 => (rx, 1.0),
                            _ => (rx, ry),
                        };
                        if matches!(handle, 0 | 2 | 4 | 6) && !shift {
                            let k = if rx.abs() > ry.abs() { rx } else { ry };
                            sx = k;
                            sy = k;
                        }
                        let (sx, sy) = (if sx.abs() < 0.001 { 0.001 } else { sx }, if sy.abs() < 0.001 { 0.001 } else { sy });
                        self.scene_mut().set_transforms(orig, |xf| xf.then(Xf::scale_about(sx, sy, anchor)));
                        self.touch();
                    }
                    Drag::Rotate { centre, from, orig } => {
                        let (centre, from) = (*centre, *from);
                        let mut a = (w.y - centre.y).atan2(w.x - centre.x) - from;
                        if shift {
                            let step = 15f64.to_radians();
                            a = (a / step).round() * step;
                        }
                        self.scene_mut().set_transforms(orig, |xf| xf.then(Xf::rotate_about(a, centre)));
                        self.touch();
                    }
                    Drag::Skew { horizontal, anchor, grab, orig } => {
                        let (horizontal, anchor, grab) = (*horizontal, *anchor, *grab);
                        let t = if horizontal {
                            let span = grab.y - anchor.y;
                            let k = if span.abs() > 1e-6 { (w.x - grab.x) / span } else { 0.0 };
                            Xf::skew_about(k.clamp(-4.0, 4.0), 0.0, anchor)
                        } else {
                            let span = grab.x - anchor.x;
                            let k = if span.abs() > 1e-6 { (w.y - grab.y) / span } else { 0.0 };
                            Xf::skew_about(0.0, k.clamp(-4.0, 4.0), anchor)
                        };
                        self.scene_mut().set_transforms(orig, |xf| xf.then(t));
                        self.touch();
                    }
                    Drag::NodeMove { start, orig } => {
                        let (mut dx, mut dy) = (w.x - start.x, w.y - start.y);
                        if self.ed().snap {
                            dx = self.ed().to_grid(dx);
                            dy = self.ed().to_grid(dy);
                        }
                        let orig = orig.clone();
                        for ((id, ci, ni), n0) in orig {
                            if let Some(c) = self.contour_mut(id, ci) {
                                if ni < c.nodes.len() {
                                    let mut n = n0;
                                    n.translate(dx, dy);
                                    c.nodes[ni] = n;
                                }
                            }
                        }
                        self.touch();
                    }
                    Drag::HandleMove { node, out } => {
                        let (node, out) = (*node, *out);
                        let w = self.snapped(w);
                        if let Some(c) = self.contour_mut(node.0, node.1) {
                            if node.2 < c.nodes.len() {
                                c.drag_handle(node.2, out, w);
                            }
                        }
                        self.touch();
                    }
                    Drag::Bend { .. } => super::bend_ui::drag(self, o, m, shift),
                    Drag::Round { .. } => super::round_ui::drag(self, o, m, shift),
                    Drag::NodeMarquee { start } => {
                        let r = egui::Rect::from_two_pos(self.w2s(o, *start), m);
                        painter.rect_filled(r, 0.0, theme::accent().gamma_multiply(0.1));
                        painter.rect_stroke(r, 0.0, Stroke::new(1.0, theme::accent()), egui::StrokeKind::Middle);
                    }
                    Drag::Marquee { start } => {
                        // Left to right selects what is wholly inside (blue); right to left also what is only touched (green).
                        let c = if w.x >= start.x { theme::accent() } else { Color32::from_rgb(0x2e, 0xa0, 0x4f) };
                        let r = egui::Rect::from_two_pos(self.w2s(o, *start), m);
                        painter.rect_filled(r, 0.0, c.gamma_multiply(0.1));
                        painter.rect_stroke(r, 0.0, Stroke::new(1.0, c), egui::StrokeKind::Middle);
                    }
                    Drag::Create { start } => {
                        // Shift keeps the proportions while drawing too: a circle, a square, an even star, a level or upright line.
                        let end = super::drawn_end(self.ed().tool, *start, w, self.snapped(w), shift);
                        let st = Stroke::new(self.ed().grid_prefs.line_width, off.colour_at(*start, self.layer_color(self.ed().active_layer)));
                        let (a, b) = (self.w2s(o, *start), self.w2s(o, end));
                        match self.ed().tool {
                            Tool::Rect => {
                                painter.rect_stroke(egui::Rect::from_two_pos(a, b), 0.0, st, egui::StrokeKind::Middle);
                            }
                            Tool::Ellipse => {
                                let r = egui::Rect::from_two_pos(a, b);
                                let pts: Vec<Pos2> = (0..64)
                                    .map(|i| {
                                        let t = i as f32 / 64.0 * std::f32::consts::TAU;
                                        r.center() + egui::vec2(t.cos() * r.width() / 2.0, t.sin() * r.height() / 2.0)
                                    })
                                    .collect();
                                painter.add(egui::Shape::closed_line(pts, st));
                            }
                            Tool::Triangle | Tool::Star | Tool::Polygon | Tool::Heart | Tool::Spiral => {
                                let r = egui::Rect::from_two_pos(a, b);
                                let (wm, hm) = ((r.width() / self.ed().view.zoom) as f64, (r.height() / self.ed().view.zoom) as f64);
                                if let Some(ct) = self.auto_contour(wm, hm) {
                                    let pts: Vec<Pos2> = ct.flatten(0.1).pts.iter().map(|p| r.min + egui::vec2(p.x as f32 * self.ed().view.zoom, p.y as f32 * self.ed().view.zoom)).collect();
                                    painter.add(if ct.closed { egui::Shape::closed_line(pts, st) } else { egui::Shape::line(pts, st) });
                                }
                            }
                            _ => {
                                painter.line_segment([a, b], st);
                            }
                        }
                    }
                }
            }
        }
        // Guide lines of the object snapping, through the whole work area.
        if self.ed().drag.is_some() {
            let st = Stroke::new(1.0, Color32::from_rgb(0xe0, 0x30, 0xc0));
            if let Some(x) = self.ed().snap_guides.0 {
                let sx = self.w2s(o, Pt::new(x, 0.0)).x;
                painter.line_segment([Pos2::new(sx, bed.min.y), Pos2::new(sx, bed.max.y)], st);
            }
            if let Some(y) = self.ed().snap_guides.1 {
                let sy = self.w2s(o, Pt::new(0.0, y)).y;
                painter.line_segment([Pos2::new(bed.min.x, sy), Pos2::new(bed.max.x, sy)], st);
            }
        }
        // The tool cursors belong to the work area: outside it (and while nothing is being dragged) the pointer is the ordinary one.
        if self.ed().drag.is_none() && !mouse.is_some_and(|m| bed.contains(m)) {
            ui.ctx().set_cursor_icon(CursorIcon::Default);
        }
        // A drag of the editor ends when the button is let go, also when the release itself was not seen by the work area.
        let let_go = self.ed().drag.is_some() && !resp.dragged() && !resp.drag_stopped();
        if resp.drag_stopped_by(PointerButton::Primary) || let_go {
            self.ed_mut().snap_guides = (None, None);
            self.ed_mut().snap_targets = None;
            if matches!(self.ed().drag, Some(Drag::Bend { .. })) {
                super::bend_ui::release(self);
            }
            if matches!(self.ed().drag, Some(Drag::Round { .. })) {
                super::round_ui::release(self);
            }
            if let (Some(d), Some(m)) = (self.ed_mut().drag.take(), hpos) {
                let w = self.s2w(o, m);
                match d {
                    // A single node dropped onto another one: the two become one.
                    Drag::NodeMove { orig, .. } if orig.len() == 1 => {
                        let tol = 8.0 / self.ed().view.zoom.max(1e-6) as f64;
                        self.join_dropped_node(orig[0].0, tol);
                    }
                    Drag::Marquee { start } => {
                        let r = Rect::from_pts([start, w]).unwrap();
                        let hits = self.marquee_hits(&r, w.x >= start.x);
                        for id in hits {
                            for m in self.scene().group_of(id) {
                                if !self.ed().sel.contains(&m) {
                                    self.ed_mut().sel.push(m);
                                }
                            }
                        }
                    }
                    Drag::NodeMarquee { start } => {
                        let r = Rect::from_pts([start, w]).unwrap();
                        let mut hits = vec![];
                        for (id, cs) in self.bezier_shapes() {
                            for (ci, c) in cs.iter().enumerate() {
                                for (ni, n) in c.nodes.iter().enumerate() {
                                    if r.contains(n.p) {
                                        hits.push((id, ci, ni));
                                    }
                                }
                            }
                        }
                        for h in hits {
                            if !self.ed().node_sel.contains(&h) {
                                self.ed_mut().node_sel.push(h);
                            }
                        }
                    }
                    Drag::Create { start } => {
                        let end = super::drawn_end(self.ed().tool, start, w, self.snapped(w), shift);
                        let r = Rect::from_pts([start, end]).unwrap();
                        if r.width().max(r.height()) > 0.2 {
                            self.checkpoint();
                            let layer = self.ed().active_layer;
                            let id = match self.ed().tool {
                                Tool::Rect => self.scene_mut().add(layer, Kind::Rect { w: r.width(), h: r.height() }, Xf::translate(r.min.x, r.min.y)),
                                Tool::Ellipse => self.scene_mut().add(layer, Kind::Ellipse { w: r.width(), h: r.height() }, Xf::translate(r.min.x, r.min.y)),
                                Tool::Triangle | Tool::Star | Tool::Polygon | Tool::Heart | Tool::Spiral => match self.auto_contour(r.width(), r.height()) {
                                    Some(ct) => self.scene_mut().add(layer, Kind::Bezier(vec![ct]), Xf::translate(r.min.x, r.min.y)),
                                    None => 0,
                                },
                                _ => self.scene_mut().add(layer, Kind::Path(vec![Polyline::new(vec![start, end], false)]), Xf::IDENTITY),
                            };
                            self.ed_mut().sel = vec![id];
                            if matches!(self.ed().tool, Tool::Polygon | Tool::Spiral) {
                                // The small window stays while the tool is active; its number now edits this shape.
                                self.ed_mut().last_param = Some((self.ed().tool, id, r.width(), r.height()));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        // pen preview
        if self.ed().tool == Tool::Pen && !self.ed().pen_pts.is_empty() {
            let st = Stroke::new(self.ed().grid_prefs.line_width, off.colour_at(self.ed().pen_pts[0], self.layer_color(self.ed().active_layer)));
            let mut pts: Vec<Pos2> = self.ed().pen_pts.iter().map(|p| self.w2s(o, *p)).collect();
            if let Some(m) = mouse {
                // With Shift the end is shown where a click puts it, unless the click would close the line.
                let close = pts.len() >= 3 && pts[0].distance(m) < 9.0;
                let w = self.s2w(o, m);
                let last = self.ed().pen_pts[self.ed().pen_pts.len() - 1];
                pts.push(if shift && !close { self.w2s(o, super::keep_straight(last, w, self.snapped(w), true)) } else { m });
            }
            for p in &pts {
                painter.circle_filled(*p, 3.0, theme::accent());
            }
            painter.add(egui::Shape::line(pts, st));
        }

        // ---- the ruler ----
        let snap = if self.ed().tool == Tool::Measure { mouse.map(|m| self.measure_snap(o, m)) } else { None };
        let live = snap.map(|(p, _)| p);
        let ink = theme::accent();
        let units = self.units();
        let machine = self.machine_units();
        let f = |v: f64| crate::units_ui::fmt_len_both(units, machine, v, 2);
        let tag = |at: Pos2, text: String| {
            let galley = painter.layout_no_wrap(text, egui::FontId::proportional(13.0), Color32::WHITE);
            let r = egui::Rect::from_min_size(at - egui::vec2(0.0, galley.size().y), galley.size()).expand2(egui::vec2(6.0, 3.0));
            painter.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(0x20, 0x20, 0x28, 225));
            painter.rect_stroke(r, 4.0, Stroke::new(1.0, ink), egui::StrokeKind::Outside);
            painter.galley(r.min + egui::vec2(6.0, 3.0), galley, Color32::WHITE);
        };
        let halo = Stroke::new(4.0, Color32::from_black_alpha(90));
        let dot = |p: Pos2| {
            painter.circle_filled(p, 3.5, Color32::WHITE);
            painter.circle_stroke(p, 3.5, Stroke::new(1.5, ink));
        };
        // A radius: dashed from the centre (a small cross) to the point, with its length.
        let radius = |c: Pt, to: Pt, name: &str| {
            let (pc, pt) = (self.w2s(o, c), self.w2s(o, to));
            painter.extend(crate::lines::dashed(rect, &[pc, pt], Stroke::new(1.6, ink), 6.0, 3.0));
            for d in [egui::vec2(5.0, 0.0), egui::vec2(0.0, 5.0)] {
                painter.line_segment([pc - d, pc + d], Stroke::new(1.4, ink));
            }
            dot(pt);
            tag(pc + (pt - pc) / 2.0 + egui::vec2(8.0, -6.0), format!("{name} {}", f(c.dist(to))));
        };
        if let Some((a, b)) = self.ed().measure.line(live) {
            let (pa, pb) = (self.w2s(o, a), self.w2s(o, b));
            painter.line_segment([pa, pb], halo);
            painter.line_segment([pa, pb], Stroke::new(if self.ed().measure.segment { 2.5 } else { 1.6 }, ink));
            dot(pa);
            dot(pb);
            tag(pa + (pb - pa) / 2.0 + egui::vec2(10.0, -10.0), super::measure_text(a, b, units, machine));
        }
        match self.ed().measure.picked.clone() {
            Some(super::Picked::Curve { pts, len, arc, at }) => {
                let line: Vec<Pos2> = pts.iter().map(|q| self.w2s(o, *q)).collect();
                painter.add(egui::Shape::line(line.clone(), halo));
                painter.add(egui::Shape::line(line, Stroke::new(2.5, ink)));
                let text = match arc {
                    Some((_, r)) => format!("L {}   R {}", f(len), f(r)),
                    None => format!("L {}", f(len)),
                };
                tag(self.w2s(o, at) + egui::vec2(12.0, 22.0), text);
                if let Some((c, _)) = arc {
                    radius(c, at, "R");
                }
            }
            Some(super::Picked::Ellipse { c, ax, ay, at }) => {
                let (rx, ry) = (ax.x.hypot(ax.y), ay.x.hypot(ay.y));
                if (rx - ry).abs() < 1e-6 {
                    radius(c, at, "R");
                    tag(self.w2s(o, c) + egui::vec2(10.0, 26.0), format!("Ø {}", f(2.0 * rx)));
                } else {
                    radius(c, Pt::new(c.x + ax.x, c.y + ax.y), "Rx");
                    radius(c, Pt::new(c.x + ay.x, c.y + ay.y), "Ry");
                    radius(c, at, "r");
                }
            }
            None => {}
        }
        // Where the ruler would take the point: a square on a node, a diamond in the middle of a segment, a circle on a centre.
        if let Some((p, Some(kind))) = snap {
            let ps = self.w2s(o, p);
            let st = Stroke::new(1.6, Color32::from_rgb(0xff, 0x8c, 0x1a));
            match kind {
                super::ruler::SnapKind::Node => {
                    painter.rect_stroke(egui::Rect::from_center_size(ps, egui::vec2(9.0, 9.0)), 0.0, st, egui::StrokeKind::Middle);
                }
                super::ruler::SnapKind::Middle => {
                    let d = 6.0;
                    painter.add(egui::Shape::closed_line(vec![ps + egui::vec2(0.0, -d), ps + egui::vec2(d, 0.0), ps + egui::vec2(0.0, d), ps + egui::vec2(-d, 0.0)], st));
                }
                super::ruler::SnapKind::Centre => {
                    painter.circle_stroke(ps, 5.5, st);
                }
            }
        }

        self.rulers(&painter, rect);

        // Floating node-editing toolbar: it goes away when you click another window, such as the preview, and comes
        // back when you click the work area again.
        if self.ed().tool != Tool::Node {
            self.ed_mut().node_bar_active = true;
        } else if let Some(p) = ui.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None }) {
            self.ed_mut().node_bar_active = ui.ctx().layer_id_at(p).map_or(true, |l| l.order == egui::Order::Background || l.id == egui::Id::unique("node_bar"));
        }
        if self.ed().tool == Tool::Node && self.ed().node_bar_active {
            let ctx = ui.ctx().clone();
            egui::Area::new(egui::Id::unique("node_bar")).order(egui::Order::Middle).fixed_pos(rect.min + egui::vec2(28.0, 26.0)).show(&ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| self.node_bar(ui));
                });
            });
        }
        super::keys::shape_popup(self, &ui.ctx().clone());
    }


    fn rulers(&self, painter: &egui::Painter, rect: egui::Rect) {
        let t = 18.0;
        let bg = theme::panel();
        painter.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), t)), 0.0, bg);
        painter.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(t, rect.height())), 0.0, bg);
        // Work in display units: `k` is millimetres per unit, `z` pixels per millimetre.
        let units = self.units();
        let k = units.to_mm(1.0);
        let z = self.ed().view.zoom as f64;
        let major = nice_step(60.0 / (z * k));
        let minor = major / 5.0;
        let decimals = if major >= 1.0 { 0 } else { (-major.log10()).ceil() as usize };
        let label = |v: f64| format!("{:.*}", decimals, v);
        let font = egui::FontId::proportional(9.5);
        let tick = Stroke::new(1.0, theme::text_dim());
        // The numbers are those of the machine (see `work_axes`): along each axis `a + d * mm`, in display units.
        let axes = self.work_axes();
        let pan = self.ed().view.pan;
        // The ticks of one ruler: each shown value `v` (display units) and its place on the screen along the ruler.
        let ticks = |(a, d): (f64, f64), pan: f32, len: f32, at: &mut dyn FnMut(f32, f64, bool)| {
            // The millimetres of the work area at both ends of the ruler, and the numbers shown there.
            let (m0, m1) = ((-pan) as f64 / z, (len - pan) as f64 / z);
            let (s0, s1) = ((a + d * m0) / k, (a + d * m1) / k);
            // Counted in whole minor steps, so the zero is 0 (not -0 from adding up the steps).
            let (first, last) = ((s0.min(s1) / minor).floor() as i64, (s0.max(s1) / minor).ceil() as i64);
            for i in first..=last {
                let v = if i == 0 { 0.0 } else { i as f64 * minor };
                let mm = (v * k - a) / d;
                let is_major = ((v / major).round() * major - v).abs() < minor * 0.01;
                at(pan + (mm * z) as f32, v, is_major);
            }
        };
        ticks(axes.x, pan.x, rect.width(), &mut |p, v, is_major| {
            let sx = rect.min.x + p;
            if sx > rect.min.x + t {
                painter.line_segment([Pos2::new(sx, rect.min.y + if is_major { 2.0 } else { 12.0 }), Pos2::new(sx, rect.min.y + t)], tick);
                if is_major {
                    painter.text(Pos2::new(sx + 2.0, rect.min.y + 1.0), egui::Align2::LEFT_TOP, label(v), font.clone(), theme::text_dim());
                }
            }
        });
        ticks(axes.y, pan.y, rect.height(), &mut |p, v, is_major| {
            let sy = rect.min.y + p;
            if sy > rect.min.y + t {
                painter.line_segment([Pos2::new(rect.min.x + if is_major { 2.0 } else { 12.0 }, sy), Pos2::new(rect.min.x + t, sy)], tick);
                if is_major {
                    painter.text(Pos2::new(rect.min.x + 1.0, sy + 2.0), egui::Align2::LEFT_TOP, label(v), font.clone(), theme::text_dim());
                }
            }
        });
        painter.rect_filled(egui::Rect::from_min_size(rect.min, egui::vec2(t, t)), 0.0, theme::panel_dark());
    }
}

impl<T: EditorHost> EditorCanvas for T {}

/// A click on a ghost of the other side: with Shift or Ctrl it joins the selection (or leaves it) as the reference to align to,
/// else it is the only thing selected.
fn pick_ghost(ed: &mut super::EditorState, g: u64, multi: bool) {
    if multi {
        if let Some(i) = ed.ghost_sel.iter().position(|x| *x == g) {
            ed.ghost_sel.remove(i);
        } else {
            ed.ghost_sel.push(g);
        }
    } else {
        ed.sel.clear();
        ed.ghost_sel = vec![g];
    }
}

//! The arc of the selection. Everything can be bent: one shape, several, groups, pictures. Three ways to it: the handle under the
//! selection on the work area, the *Arc* in Properties, and the window *Bend into an arc…* with the radius too. A text selected alone
//! stays a text with an arc of its own; everything else is bent together as one piece and remembers what it was, so its arc can be
//! changed and taken away later ([`base_core::bend::Bent`]).
use super::{Drag, EditorHost, Tool};
use crate::i18n::tr;
use crate::theme;
use crate::units_ui::drag_len;
use base_core::bend::{bend_shapes, frame_of, known_frame, picture_grid, Frame, GRID};
use base_core::geom::Pt;
use base_core::scene::{Kind, Shape};
use egui::{Color32, Pos2, RichText, Stroke};
use std::collections::{HashMap, HashSet};

/// What the window holds while it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct BendDlg {
    pub angle: f64,
    /// The selection the angle was set for; another one starts with its own.
    sel: Vec<u64>,
}

/// An arc that is only shown yet.
#[derive(Clone, Debug, PartialEq)]
pub struct ArcLive {
    pub angle: f64,
    sel: Vec<u64>,
    /// Chosen with the handle: it goes when the handle is no longer held.
    handle: bool,
}

/// What an angle means, beside the fields that set it.
pub const ANGLE_HINT: &str = "Above 0 the middle goes up (an arch), below 0 it goes down (a smile); 0 is straight.";
/// What the handle under the selection is for.
const HANDLE_HINT: &str = "Drag up or down to bend the selection into an arc (Shift: steps of 15°). Double-click: straight.";

/// The angle the window starts with for shapes that are straight.
const START: f64 = 60.0;
/// How far under the selection its handle is, and how big (points).
const HANDLE_GAP: f32 = 26.0;
const HANDLE_R: f32 = 8.0;

/// The shapes of `sel` that can be bent: not locked, no nesting areas.
fn parts_of<'a, H: EditorHost + ?Sized>(h: &'a H, sel: &[u64]) -> Vec<&'a Shape> {
    let sel: HashSet<u64> = sel.iter().copied().collect();
    h.scene().shapes.iter().filter(|s| sel.contains(&s.id) && !s.locked && !s.nest_area).collect()
}

fn parts<H: EditorHost + ?Sized>(h: &H) -> Vec<&Shape> {
    parts_of(h, &h.ed().sel)
}

/// Can the selection be bent?
pub fn can_bend<H: EditorHost + ?Sized>(h: &H) -> bool {
    !h.ed().locked && !parts(h).is_empty()
}

/// Open the window for the selection.
pub fn open<H: EditorHost + ?Sized>(h: &mut H) {
    if !can_bend(h) {
        h.say(tr("Select something first.").to_string());
        return;
    }
    let angle = known_frame(&parts(h)).map(|f| f.angle).filter(|a| *a != 0.0).unwrap_or(START);
    let sel = h.ed().sel.clone();
    h.ed_mut().bend = Some(BendDlg { angle, sel });
}

/// The arc being chosen (in the window, with the handle, in Properties) and the shapes it is for.
fn chosen<H: EditorHost + ?Sized>(h: &H) -> Option<(f64, &[u64])> {
    let ed = h.ed();
    ed.arc_live.as_ref().map(|l| (l.angle, &l.sel[..])).or_else(|| ed.bend.as_ref().map(|d| (d.angle, &ed.sel[..])))
}

/// The bent shapes to draw in place of the selected ones while the arc is being chosen.
pub(crate) fn preview<H: EditorHost + ?Sized>(h: &H) -> HashMap<u64, Shape> {
    let Some((angle, sel)) = chosen(h) else { return HashMap::new() };
    bend_shapes(&parts_of(h, sel), angle, true).into_iter().map(|s| (s.id, s)).collect()
}

/// The picture `s` drawn with `tex` as it will be bent, while the arc is being chosen; `None` when it is not one of those.
pub(crate) fn picture_mesh<H: EditorHost + ?Sized>(h: &H, o: Pos2, s: &Shape, tex: egui::TextureId, tint: Color32) -> Option<egui::Mesh> {
    let (angle, sel) = chosen(h)?;
    if !sel.contains(&s.id) || s.locked {
        return None;
    }
    let grid = picture_grid(&parts_of(h, sel), s, angle)?;
    let mut mesh = egui::Mesh::with_texture(tex);
    mesh.vertices = grid.iter().map(|(p, t)| egui::epaint::Vertex { pos: h.w2s(o, *p), uv: egui::pos2(t.x as f32, t.y as f32), color: tint }).collect();
    let row = GRID.0 as u32 + 1;
    for j in 0..GRID.1 as u32 {
        for i in 0..GRID.0 as u32 {
            let a = j * row + i;
            mesh.indices.extend_from_slice(&[a, a + 1, a + row, a + 1, a + row + 1, a + row]);
        }
    }
    Some(mesh)
}

/// Bend the shapes `sel` by `angle`: one step of undo, none when nothing changes.
fn commit<H: EditorHost + ?Sized>(h: &mut H, sel: &[u64], angle: f64) {
    let made = bend_shapes(&parts_of(h, sel), angle, false);
    if made.iter().all(|n| h.scene().shape(n.id) == Some(n)) {
        return;
    }
    h.checkpoint();
    for n in made {
        if let Some(s) = h.scene_mut().unlocked_mut(n.id) {
            *s = n;
        }
    }
    h.ed_mut().node_sel.clear();
    h.touch();
}

/// Make the arc that is only shown, when it is chosen: the handle or the slider was let go, or the number was typed in. Called by the
/// work area and by Properties, whichever is there.
pub(crate) fn settle<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    let Some(l) = &h.ed().arc_live else { return };
    if l.handle {
        // The drag ended without a release that the work area saw: nothing is bent.
        if !matches!(h.ed().drag, Some(Drag::Bend { .. })) {
            h.ed_mut().arc_live = None;
        }
    } else if !ctx.input(|i| i.pointer.any_down()) && !ctx.text_edit_focused() {
        if let Some(l) = h.ed_mut().arc_live.take() {
            commit(h, &l.sel, l.angle);
        }
    }
}

/// What the arc of the selection is measured on, quick enough for every frame.
fn frame<H: EditorHost + ?Sized>(h: &H) -> Option<Frame> {
    let parts = parts(h);
    if parts.is_empty() || h.ed().locked {
        return None;
    }
    known_frame(&parts).or_else(|| h.sel_bounds().filter(|b| b.width() > 1e-6).map(Frame::straight))
}

// ---- the handle on the work area ----

/// How far (points) the handle goes for a full circle: as far as the selection is long, but enough for a small one to be bent with care.
fn travel(f: &Frame, zoom: f32) -> f64 {
    (f.length() * zoom as f64).max(220.0)
}

/// Where the handle of the selection is: under it, or over it when there is no room in sight under it.
pub(crate) fn handle_at<H: EditorHost + ?Sized>(h: &H, o: Pos2) -> Option<Pos2> {
    let ed = h.ed();
    if ed.tool != Tool::Select || ed.locked || ed.bend.is_some() || parts(h).is_empty() {
        return None;
    }
    let b = h.sel_bounds().filter(|b| b.width() > 1e-6)?;
    let (top, low) = (h.w2s(o, Pt::new(b.center().x, b.min.y)), h.w2s(o, Pt::new(b.center().x, b.max.y)));
    let under = low + egui::vec2(0.0, HANDLE_GAP);
    let over = top - egui::vec2(0.0, HANDLE_GAP);
    let seen = |p: Pos2| p.y > o.y + HANDLE_R && p.y < o.y + ed.canvas_avail.1 - HANDLE_R;
    Some(if !seen(under) && seen(over) { over } else { under })
}

/// Is the handle, which is at `at`, under the mouse?
pub(crate) fn hit(at: Option<Pos2>, mouse: Pos2) -> bool {
    at.is_some_and(|p| p.distance(mouse) <= HANDLE_R + 3.0)
}

/// The handle was taken at `mouse`.
pub(crate) fn grab<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2) {
    let (Some(at), Some(f)) = (handle_at(h, o), frame_of(&parts(h))) else { return };
    let (at, grab) = (h.s2w(o, at), h.s2w(o, mouse));
    let sel = h.ed().sel.clone();
    h.ed_mut().drag = Some(Drag::Bend { at, grab, frame: f, from: f.angle });
    h.ed_mut().arc_live = Some(ArcLive { angle: f.angle, sel, handle: true });
}

/// The handle is held at `mouse`.
pub(crate) fn drag<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2, steps: bool) {
    let Some(Drag::Bend { grab, frame, from, .. }) = h.ed().drag.clone() else { return };
    let (up, moved) = (frame.up(), mouse - h.w2s(o, grab));
    let way = moved.x as f64 * up.x + moved.y as f64 * up.y;
    let mut angle = from + way / travel(&frame, h.ed().view.zoom) * 360.0;
    angle = if steps { (angle / 15.0).round() * 15.0 } else if angle.abs() < 2.0 { 0.0 } else { (angle * 2.0).round() / 2.0 };
    let (down, up) = frame.limits();
    angle = angle.clamp(-up.floor(), down.floor());
    if let Some(l) = &mut h.ed_mut().arc_live {
        l.angle = angle;
    }
}

/// The handle was let go: the arc is made.
pub(crate) fn release<H: EditorHost + ?Sized>(h: &mut H) {
    h.ed_mut().drag = None;
    if let Some(l) = h.ed_mut().arc_live.take() {
        commit(h, &l.sel, l.angle);
    }
}

/// Give up the arc that is being dragged; false when there is none.
pub(crate) fn cancel<H: EditorHost + ?Sized>(h: &mut H) -> bool {
    if !matches!(h.ed().drag, Some(Drag::Bend { .. })) {
        return false;
    }
    h.ed_mut().drag = None;
    h.ed_mut().arc_live = None;
    true
}

/// The selection made straight (a double click on the handle).
pub(crate) fn straight<H: EditorHost + ?Sized>(h: &mut H) {
    h.ed_mut().drag = None;
    h.ed_mut().arc_live = None;
    let sel = h.ed().sel.clone();
    commit(h, &sel, 0.0);
}

/// The handle at `at`, and while it is held the line of the arc and its angle.
pub(crate) fn paint<H: EditorHost + ?Sized>(h: &H, painter: &egui::Painter, o: Pos2, at: Option<Pos2>, mouse: Option<Pos2>) {
    let over = mouse.is_some_and(|m| hit(at, m));
    let ink = theme::accent();
    let held = match (&h.ed().drag, &h.ed().arc_live) {
        (Some(Drag::Bend { at, frame, from, .. }), Some(l)) => {
            let up = frame.up();
            let way = ((l.angle - from) / 360.0 * travel(frame, h.ed().view.zoom)) as f32;
            Some((h.w2s(o, *at) + egui::vec2(up.x as f32, up.y as f32) * way, *frame, l.angle))
        }
        (Some(_), _) => return,
        _ => None,
    };
    let Some(p) = held.map(|x| x.0).or(at) else { return };
    if let Some((_, f, angle)) = held {
        let line: Vec<Pos2> = f.arc(angle).iter().map(|q| h.w2s(o, *q)).collect();
        painter.extend(crate::lines::dashed(painter.clip_rect(), &line, Stroke::new(1.5, ink), 7.0, 4.0));
        let text = painter.layout_no_wrap(format!("{angle}°"), egui::FontId::proportional(13.0), theme::text());
        let r = egui::Rect::from_min_size(p + egui::vec2(HANDLE_R + 8.0, -text.size().y / 2.0), text.size());
        painter.rect(r.expand2(egui::vec2(5.0, 2.0)), 3.0, theme::panel(), Stroke::new(1.0, ink), egui::StrokeKind::Middle);
        painter.galley(r.min, text, theme::text());
    }
    let (fill, line) = if over || held.is_some() { (ink, Color32::WHITE) } else { (Color32::WHITE, ink) };
    painter.circle(p, HANDLE_R, fill, Stroke::new(1.5, ink));
    // A little arch, so that it is seen what it does.
    let arch: Vec<Pos2> = (0..=10).map(|i| (i as f32 / 10.0 * 2.0 - 1.0) * 1.05).map(|a| p + egui::vec2(a.sin() * 5.0, 2.6 - a.cos() * 5.0)).collect();
    painter.add(egui::Shape::line(arch, Stroke::new(1.6, line)));
}

/// What to say when the mouse rests on the handle.
pub(crate) fn handle_hint() -> &'static str {
    tr(HANDLE_HINT)
}

// ---- Properties ----

/// The section *Arc* of Properties, for everything that can be bent; a text by itself has the arc among its own settings.
pub(crate) fn section<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui) {
    settle(h, ui.ctx());
    if matches!(parts(h)[..], [Shape { kind: Kind::Text(_), .. }]) {
        return;
    }
    let Some(f) = frame(h) else { return };
    let (down, up) = f.limits();
    let (down, up) = (down.floor(), up.floor());
    ui.separator();
    crate::widgets::section_title(ui, "bend-arc", &tr("Arc"));
    let was = h.ed().arc_live.as_ref().map_or(f.angle, |l| l.angle);
    let mut angle = was;
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 110.0).clamp(60.0, 220.0);
        ui.add(egui::Slider::new(&mut angle, -up..=down).step_by(1.0).suffix("°")).on_hover_text(tr(ANGLE_HINT));
        if ui.add_enabled(was != 0.0, egui::Button::new("0°")).on_hover_text(tr("Straight")).clicked() {
            angle = 0.0;
        }
    });
    if angle != was {
        let sel = h.ed().sel.clone();
        h.ed_mut().arc_live = Some(ArcLive { angle, sel, handle: false });
    }
}

// ---- the window ----

/// Where the window opens: at the lower edge of the canvas, or at the upper one when the selection is in the lower half, so that it
/// does not cover what is being bent.
///
/// A window keeps the place it was moved to, so each edge has a window of its own (the first value).
fn place<H: EditorHost + ?Sized>(h: &H) -> (&'static str, egui::Pos2) {
    let o = h.ed().canvas_origin;
    let (w, high) = h.ed().canvas_avail;
    let low = h.sel_bounds().is_some_and(|b| h.w2s(o, b.center()).y - o.y > high / 2.0);
    let x = (w - 380.0).max(0.0) / 2.0;
    if low { ("w_bend_top", o + egui::vec2(x, 12.0)) } else { ("w_bend", o + egui::vec2(x, (high - 250.0).max(0.0))) }
}

/// The window.
pub fn window<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    let Some(mut d) = h.ed().bend.clone() else { return };
    if !can_bend(h) {
        h.ed_mut().bend = None;
        return;
    }
    if d.sel != h.ed().sel {
        open(h);
        let Some(now) = h.ed().bend.clone() else { return };
        d = now;
    }
    let Some(f) = frame(h) else {
        h.ed_mut().bend = None;
        return;
    };
    let (length, (down, up)) = (f.length(), f.limits());
    let units = h.units();
    let text_alone = matches!(parts(h)[..], [Shape { kind: Kind::Text(_), .. }]);
    let (mut stays, mut go) = (true, false);
    let title = tr("Bend into an arc…").trim_end_matches('…');
    let (id, pos) = place(h);
    crate::window::popup_at(ctx, id, title, [360.0, 190.0], Some(pos), &mut stays, |_| {}, |ui| {
        let (down, up) = (down.floor(), up.floor());
        d.angle = d.angle.clamp(-up, down);
        egui::Grid::new("bend_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label(tr("Angle"));
            ui.spacing_mut().slider_width = 190.0;
            ui.add(egui::Slider::new(&mut d.angle, -up..=down).step_by(1.0).suffix("°")).on_hover_text(tr(ANGLE_HINT));
            ui.end_row();
            ui.label(tr("Radius"));
            // The smallest radius is that of the largest angle.
            let least = length / if d.angle < 0.0 { up } else { down }.max(1.0).to_radians();
            let mut r = if d.angle.abs() < 0.05 { 0.0 } else { length / d.angle.abs().to_radians() };
            let was = r;
            if d.angle.abs() < 0.05 {
                ui.label("∞");
            } else {
                drag_len(ui, units, &mut r, 0.5, Some((least, 1.0e6)));
            }
            if (r - was).abs() > 1e-9 {
                d.angle = (length / r).to_degrees().copysign(d.angle);
            }
            ui.end_row();
        });
        ui.label(RichText::new(tr(ANGLE_HINT)).color(theme::text_dim()));
        let what = if text_alone { tr("The text stays a text: its words, its font and its arc can be changed in Properties.") } else { tr("The selected shapes are bent together as one piece and become curves.") };
        ui.label(RichText::new(what).color(theme::text_dim()));
        if !text_alone {
            ui.label(RichText::new(tr("The arc can be changed later; 0° makes them straight again.")).color(theme::text_dim()));
        }
        ui.add_space(4.0);
        go = crate::widgets::apply_button(ui, tr("Apply")).clicked();
    });
    if go {
        h.ed_mut().bend = None;
        let sel = h.ed().sel.clone();
        commit(h, &sel, d.angle);
    } else {
        h.ed_mut().bend = stays.then_some(d);
    }
}

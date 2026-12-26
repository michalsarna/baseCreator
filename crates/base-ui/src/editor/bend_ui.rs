//! The arc of the selection. Everything can be bent: one shape, several, groups, pictures, up–down or left–right. Three ways to it: the
//! handles beside the selection on the work area (under it for up–down, at its right for left–right), the *Arc* in Properties, and the
//! window *Bend into an arc…* with the radius too. A text selected alone stays a text with an arc of its own; everything else is bent
//! together as one piece and remembers what it was, so its arcs can be changed and taken away later ([`base_core::bend::Bent`]). The two
//! arcs are there side by side: changing one leaves the other as it is.
use super::{Drag, EditorHost, Tool};
use crate::i18n::tr;
use crate::theme;
use crate::units_ui::drag_len;
use base_core::bend::{bend_shapes, frame_of, known_frame, picture_grid, Arcs, Frame, GRID};
use base_core::scene::{Kind, Shape};
use egui::{Color32, Pos2, RichText, Stroke};
use std::collections::{HashMap, HashSet};

/// What the window holds while it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct BendDlg {
    pub arcs: Arcs,
    /// The selection the arcs were set for; another one starts with its own.
    sel: Vec<u64>,
}

/// Arcs that are only shown yet.
#[derive(Clone, Debug, PartialEq)]
pub struct ArcLive {
    pub arcs: Arcs,
    sel: Vec<u64>,
    /// Chosen with the handle: it goes when the handle is no longer held.
    handle: bool,
}

/// What an angle means, beside the fields that set it.
pub const ANGLE_HINT: &str = "Above 0 the middle goes up (an arch), below 0 it goes down (a smile); 0 is straight.";
const SIDE_ANGLE_HINT: &str = "Above 0 the middle goes to the right, below 0 it goes to the left; 0 is straight.";
/// What the handles beside the selection are for: up–down and left–right.
const HANDLE_HINT: &str = "Drag up or down to bend the selection into an arc (Shift: steps of 15°). Double-click: straight.";
const SIDE_HINT: &str = "Drag left or right to bend the selection into an arc running from top to bottom (Shift: steps of 15°). Double-click: straight.";

/// The angle the window starts with for shapes that are straight.
const START: f64 = 60.0;
/// How far under the selection its handle is, and how big (points).
const HANDLE_GAP: f32 = 26.0;
const HANDLE_R: f32 = 8.0;

/// The shapes of `sel` that can be bent: not locked, no nesting areas.
pub(super) fn parts_of<'a, H: EditorHost + ?Sized>(h: &'a H, sel: &[u64]) -> Vec<&'a Shape> {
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
    let arcs = known_frame(&parts(h)).map(|f| f.arcs).filter(|a| !a.is_straight()).unwrap_or(Arcs { up: START, side: 0.0 });
    let sel = h.ed().sel.clone();
    h.ed_mut().bend = Some(BendDlg { arcs, sel });
}

/// The arcs being chosen (in the window, with a handle, in Properties) and the shapes they are for.
fn chosen<H: EditorHost + ?Sized>(h: &H) -> Option<(Arcs, &[u64])> {
    let ed = h.ed();
    ed.arc_live.as_ref().map(|l| (l.arcs, &l.sel[..])).or_else(|| ed.bend.as_ref().map(|d| (d.arcs, &ed.sel[..])))
}

/// The bent shapes to draw in place of the selected ones while the arc is being chosen.
pub(crate) fn preview<H: EditorHost + ?Sized>(h: &H) -> HashMap<u64, Shape> {
    let Some((arcs, sel)) = chosen(h) else { return HashMap::new() };
    bend_shapes(&parts_of(h, sel), arcs, true).into_iter().map(|s| (s.id, s)).collect()
}

/// The picture `s` drawn with `tex` as it will be bent, while the arc is being chosen; `None` when it is not one of those.
pub(crate) fn picture_mesh<H: EditorHost + ?Sized>(h: &H, o: Pos2, s: &Shape, tex: egui::TextureId, tint: Color32) -> Option<egui::Mesh> {
    let (arcs, sel) = chosen(h)?;
    if !sel.contains(&s.id) || s.locked {
        return None;
    }
    let grid = picture_grid(&parts_of(h, sel), s, arcs)?;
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

/// Bend the shapes `sel` into `arcs`: one step of undo, none when nothing changes.
fn commit<H: EditorHost + ?Sized>(h: &mut H, sel: &[u64], arcs: Arcs) {
    let made = bend_shapes(&parts_of(h, sel), arcs, false);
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
            commit(h, &l.sel, l.arcs);
        }
    }
}

/// What the arcs of the selection are measured on, quick enough for every frame: the box of the selection when it has none.
fn frame<H: EditorHost + ?Sized>(h: &H) -> Option<Frame> {
    let parts = parts(h);
    if parts.is_empty() || h.ed().locked {
        return None;
    }
    known_frame(&parts).or_else(|| h.sel_bounds().map(Frame::straight)).filter(|f| f.length(false).max(f.length(true)) > 1e-6)
}

// ---- the handle on the work area ----

/// How far (points) the handle goes for a full circle: as far as the selection is long, but enough for a small one to be bent with care.
fn travel(f: &Frame, side: bool, zoom: f32) -> f64 {
    (f.length(side) * zoom as f64).max(220.0)
}

/// The handles of the arcs of the selection on the screen: where they are (`at[0]` for the arc up–down, `at[1]` for left–right) and the
/// way the middle of an arc above 0 goes on the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Handles {
    pub at: [Option<Pos2>; 2],
    pub up: [egui::Vec2; 2],
}

/// Where the handles of the selection are: under it for up–down, at its right for left–right (turned with the shapes), or on the other side when there is no room in sight there.
pub(crate) fn handles<H: EditorHost + ?Sized>(h: &H, o: Pos2) -> Handles {
    let mut out = Handles::default();
    let ed = h.ed();
    if ed.tool != Tool::Select || ed.locked || ed.bend.is_some() || parts(h).is_empty() {
        return out;
    }
    let Some(b) = h.sel_bounds() else { return out };
    let (lo, hi) = (h.w2s(o, b.min), h.w2s(o, b.max));
    let (c, half) = (egui::Rect::from_two_pos(lo, hi).center(), (hi - lo).abs() / 2.0);
    let view = egui::Rect::from_min_size(o, egui::vec2(ed.canvas_avail.0, ed.canvas_avail.1)).shrink(HANDLE_R);
    let Some(f) = frame(h) else { return out };
    for side in [false, true] {
        if f.length(side) <= 1e-6 {
            continue;
        }
        let up = f.up(side);
        let up = egui::vec2(up.x as f32, up.y as f32);
        // From the middle, past the edge of the box.
        let reach = up.x.abs() * half.x + up.y.abs() * half.y + HANDLE_GAP;
        let way = if side { up } else { -up } * reach;
        out.at[side as usize] = Some(if !view.contains(c + way) && view.contains(c - way) { c - way } else { c + way });
        out.up[side as usize] = up;
    }
    out
}

/// Where the handle of the arc up–down is (see [`handles`]).
#[cfg(test)]
pub(crate) fn handle_at<H: EditorHost + ?Sized>(h: &H, o: Pos2) -> Option<Pos2> {
    handles(h, o).at[0]
}

/// Which handle is under the mouse: `Some(false)` the one up–down, `Some(true)` the one left–right.
pub(crate) fn hit(at: &Handles, mouse: Pos2) -> Option<bool> {
    let near = |i: usize| at.at[i].map(|p| p.distance(mouse)).filter(|d| *d <= HANDLE_R + 3.0);
    match (near(0), near(1)) {
        (Some(a), Some(b)) => Some(b < a),
        (Some(_), None) => Some(false),
        (None, Some(_)) => Some(true),
        (None, None) => None,
    }
}

/// The handle `side` was taken at `mouse`.
pub(crate) fn grab<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2, side: bool) {
    let (Some(at), Some(f)) = (handles(h, o).at[side as usize], frame_of(&parts(h))) else { return };
    let (at, grab) = (h.s2w(o, at), h.s2w(o, mouse));
    let sel = h.ed().sel.clone();
    h.ed_mut().drag = Some(Drag::Bend { at, grab, frame: f, side });
    h.ed_mut().arc_live = Some(ArcLive { arcs: f.arcs, sel, handle: true });
}

/// The handle is held at `mouse`.
pub(crate) fn drag<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2, steps: bool) {
    let Some(Drag::Bend { grab, frame, side, .. }) = h.ed().drag.clone() else { return };
    let (up, moved) = (frame.up(side), mouse - h.w2s(o, grab));
    let way = moved.x as f64 * up.x + moved.y as f64 * up.y;
    let mut angle = frame.arcs.get(side) + way / travel(&frame, side, h.ed().view.zoom) * 360.0;
    angle = if steps { (angle / 15.0).round() * 15.0 } else if angle.abs() < 2.0 { 0.0 } else { (angle * 2.0).round() / 2.0 };
    let (least, most) = frame.limits(side);
    angle = angle.clamp(least, most);
    if let Some(l) = &mut h.ed_mut().arc_live {
        l.arcs = frame.arcs.with(side, angle);
    }
}

/// The handle was let go: the arc is made.
pub(crate) fn release<H: EditorHost + ?Sized>(h: &mut H) {
    h.ed_mut().drag = None;
    if let Some(l) = h.ed_mut().arc_live.take() {
        commit(h, &l.sel, l.arcs);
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

/// The arc of the handle `side` taken away (a double click on it); the other one stays.
pub(crate) fn straight<H: EditorHost + ?Sized>(h: &mut H, side: bool) {
    h.ed_mut().drag = None;
    h.ed_mut().arc_live = None;
    let Some(f) = known_frame(&parts(h)) else { return };
    let sel = h.ed().sel.clone();
    commit(h, &sel, f.arcs.with(side, 0.0));
}

/// The handles at `at`, and while one is held the line of the arc and its angle.
pub(crate) fn paint<H: EditorHost + ?Sized>(h: &H, painter: &egui::Painter, o: Pos2, at: &Handles, mouse: Option<Pos2>) {
    let over = mouse.and_then(|m| hit(at, m));
    let ink = theme::accent();
    let held = match (&h.ed().drag, &h.ed().arc_live) {
        (Some(Drag::Bend { at, frame, side, .. }), Some(l)) => {
            let up = frame.up(*side);
            let way = ((l.arcs.get(*side) - frame.arcs.get(*side)) / 360.0 * travel(frame, *side, h.ed().view.zoom)) as f32;
            Some((h.w2s(o, *at) + egui::vec2(up.x as f32, up.y as f32) * way, Frame { arcs: l.arcs, ..*frame }, *side))
        }
        (Some(_), _) => return,
        _ => None,
    };
    let knob = |p: Pos2, up: egui::Vec2, strong: bool| {
        let (fill, line) = if strong { (ink, Color32::WHITE) } else { (Color32::WHITE, ink) };
        painter.circle(p, HANDLE_R, fill, Stroke::new(1.5, ink));
        // A little arch the way the arc goes, so that it is seen what it does.
        let right = egui::vec2(-up.y, up.x);
        let arch: Vec<Pos2> = (0..=10).map(|i| (i as f32 / 10.0 * 2.0 - 1.0) * 1.05).map(|a| p + right * (a.sin() * 5.0) - up * (2.6 - a.cos() * 5.0)).collect();
        painter.add(egui::Shape::line(arch, Stroke::new(1.6, line)));
    };
    if let Some((p, f, side)) = held {
        let angle = f.arcs.get(side);
        let line: Vec<Pos2> = f.arc(side).iter().map(|q| h.w2s(o, *q)).collect();
        painter.extend(crate::lines::dashed(painter.clip_rect(), &line, Stroke::new(1.5, ink), 7.0, 4.0));
        let text = painter.layout_no_wrap(format!("{angle}°"), egui::FontId::proportional(13.0), theme::text());
        let r = egui::Rect::from_min_size(p + egui::vec2(HANDLE_R + 8.0, -text.size().y / 2.0), text.size());
        painter.rect(r.expand2(egui::vec2(5.0, 2.0)), 3.0, theme::panel(), Stroke::new(1.0, ink), egui::StrokeKind::Middle);
        painter.galley(r.min, text, theme::text());
        let up = f.up(side);
        knob(p, egui::vec2(up.x as f32, up.y as f32), true);
        return;
    }
    for side in [false, true] {
        if let Some(p) = at.at[side as usize] {
            knob(p, at.up[side as usize], over == Some(side));
        }
    }
}

/// What to say when the mouse rests on the handle `side`.
pub(crate) fn handle_hint(side: bool) -> &'static str {
    tr(if side { SIDE_HINT } else { HANDLE_HINT })
}

/// The two arcs as they are set in Properties and in the window: the sign of each, its name, and what its angle means.
pub(crate) const WAYS: [(bool, &str, &str, &str); 2] = [(false, "↕", "Arc up–down", ANGLE_HINT), (true, "↔", "Arc left–right", SIDE_ANGLE_HINT)];

// ---- Properties ----

/// The section *Arc* of Properties, for everything that can be bent; a text by itself has the arc among its own settings.
pub(crate) fn section<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui) {
    settle(h, ui.ctx());
    if matches!(parts(h)[..], [Shape { kind: Kind::Text(_), .. }]) {
        return;
    }
    let live = h.ed().arc_live.as_ref().map(|l| l.arcs);
    let Some(mut f) = frame(h) else { return };
    f.arcs = live.unwrap_or(f.arcs);
    ui.separator();
    crate::widgets::section_title(ui, "bend-arc", &tr("Arc"));
    let mut arcs = f.arcs;
    for (side, sign, name, hint) in WAYS {
        let ((least, most), was) = (f.limits(side), f.arcs.get(side));
        let mut angle = was;
        ui.horizontal(|ui| {
            ui.label(sign).on_hover_text(tr(name));
            ui.spacing_mut().slider_width = (ui.available_width() - 130.0).clamp(60.0, 220.0);
            ui.add(egui::Slider::new(&mut angle, least..=most).step_by(1.0).suffix("°")).on_hover_text(format!("{}\n{}", tr(name), tr(hint)));
            if ui.add_enabled(was != 0.0, egui::Button::new("0°")).on_hover_text(tr("Straight")).clicked() {
                angle = 0.0;
            }
        });
        if angle != was {
            arcs = arcs.with(side, angle);
        }
    }
    if arcs != f.arcs {
        let sel = h.ed().sel.clone();
        h.ed_mut().arc_live = Some(ArcLive { arcs, sel, handle: false });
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
    let Some(mut f) = frame(h) else {
        h.ed_mut().bend = None;
        return;
    };
    let units = h.units();
    let text_alone = matches!(parts(h)[..], [Shape { kind: Kind::Text(_), .. }]);
    let (mut stays, mut go) = (true, false);
    let title = tr("Bend into an arc…").trim_end_matches('…');
    let (id, pos) = place(h);
    crate::window::popup_at(ctx, id, title, [360.0, 260.0], Some(pos), &mut stays, |_| {}, |ui| {
        egui::Grid::new("bend_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            for (side, _, name, hint) in WAYS {
                f.arcs = d.arcs;
                let ((least, most), length) = (f.limits(side), f.length(side));
                let mut angle = d.arcs.get(side).clamp(least, most);
                ui.label(tr(name));
                ui.spacing_mut().slider_width = 170.0;
                ui.add(egui::Slider::new(&mut angle, least..=most).step_by(1.0).suffix("°")).on_hover_text(tr(hint));
                ui.end_row();
                ui.label(tr("Radius"));
                // The smallest radius is that of the largest angle.
                let small = length / if angle < 0.0 { -least } else { most }.max(1.0).to_radians();
                if angle.abs() < 0.05 {
                    ui.label("∞");
                } else {
                    let mut r = length / angle.abs().to_radians();
                    let was = r;
                    drag_len(ui, units, &mut r, 0.5, Some((small, 1.0e6)));
                    if (r - was).abs() > 1e-9 {
                        angle = (length / r).to_degrees().copysign(angle);
                    }
                }
                ui.end_row();
                d.arcs = d.arcs.with(side, angle);
            }
        });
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
        commit(h, &sel, d.arcs);
    } else {
        h.ed_mut().bend = stays.then_some(d);
    }
}

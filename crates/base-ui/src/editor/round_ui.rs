//! The rounded corners of the selection. Three ways to them: the round handle at a corner of a shape selected alone, *Round corners* in
//! Properties (for everything that is selected), and the window *Round corners…*. A rounded shape remembers its sharp corners
//! ([`base_core::round::Rounded`]), so the radius can be changed and taken away later.
use super::{Drag, EditorHost, Tool};
use crate::i18n::tr;
use crate::theme;
use crate::units_ui::{drag_len, fmt_len};
use base_core::round::{can_round, corner_of, most, round_shape, Corner};
use base_core::scene::{Kind, Shape};
use egui::{Color32, Pos2, Stroke};
use std::collections::HashMap;

/// A radius that is only shown yet.
#[derive(Clone, Debug, PartialEq)]
pub struct RoundLive {
    pub radius: f64,
    sel: Vec<u64>,
    /// Chosen with the handle: it goes when the handle is no longer held.
    handle: bool,
}

const HANDLE_HINT: &str = "Drag to round the corners (Shift: steps of 1 mm). Double-click: sharp corners.";
const RADIUS_HINT: &str = "The radius of all corners; 0 makes them sharp again. It can be changed later. A text becomes curves while its corners are round.";
/// How far from its corner the handle is while that is sharp, and how big it is (points).
const HANDLE_GAP: f32 = 24.0;
const HANDLE_R: f32 = 6.5;
/// A shape smaller than this on the screen (points) has no handle: it could no longer be taken and moved.
const ROOM: f32 = 80.0;

/// The shapes of `sel` whose corners can be rounded.
fn parts_of<'a, H: EditorHost + ?Sized>(h: &'a H, sel: &[u64]) -> Vec<&'a Shape> {
    let mut parts = super::bend_ui::parts_of(h, sel);
    parts.retain(|s| can_round(s));
    parts
}

/// The radius all of `parts` have; `None` when they differ.
fn common(parts: &[&Shape]) -> Option<f64> {
    let r = parts.first()?.corner_radius();
    parts[1..].iter().all(|s| (s.corner_radius() - r).abs() < 1e-6).then_some(r)
}

/// The shapes to draw in place of the selected ones while the radius is being chosen.
pub(crate) fn preview<H: EditorHost + ?Sized>(h: &H) -> HashMap<u64, Shape> {
    let Some(l) = &h.ed().round_live else { return HashMap::new() };
    parts_of(h, &l.sel).into_iter().map(|s| (s.id, round_shape(s, l.radius).0)).collect()
}

/// Give the shapes `sel` corners of `radius` (0: sharp): one step of undo, none when nothing changes. Returns how many corners are round.
pub(crate) fn commit<H: EditorHost + ?Sized>(h: &mut H, sel: &[u64], radius: f64) -> usize {
    let made: Vec<(Shape, usize)> = parts_of(h, sel).into_iter().map(|s| if (s.corner_radius() - radius).abs() < 1e-9 && radius > 0.0 { (s.clone(), round_shape(s, radius).1) } else { round_shape(s, radius) }).collect();
    let n = made.iter().map(|(_, n)| n).sum();
    if made.iter().all(|(m, _)| h.scene().shape(m.id) == Some(m)) {
        return n;
    }
    h.checkpoint();
    for (m, _) in made {
        if let Some(s) = h.scene_mut().unlocked_mut(m.id) {
            *s = m;
        }
    }
    h.ed_mut().node_sel.clear();
    h.touch();
    n
}

/// Make the radius that is only shown, when it is chosen (see [`super::bend_ui::settle`]).
pub(crate) fn settle<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    let Some(l) = &h.ed().round_live else { return };
    if l.handle {
        if !matches!(h.ed().drag, Some(Drag::Round { .. })) {
            h.ed_mut().round_live = None;
        }
    } else if !ctx.input(|i| i.pointer.any_down()) && !ctx.text_edit_focused() {
        if let Some(l) = h.ed_mut().round_live.take() {
            commit(h, &l.sel, l.radius);
        }
    }
}

// ---- the handle on the work area ----

/// The handle: where it is on the screen, and the corner it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Handle {
    pub at: Pos2,
    corner: Corner,
}

/// Where the handle is for a corner of `radius`.
fn place<H: EditorHost + ?Sized>(h: &H, o: Pos2, c: &Corner, radius: f64) -> Pos2 {
    let way = HANDLE_GAP + (radius * c.reach) as f32 * h.ed().view.zoom;
    h.w2s(o, c.p) + egui::vec2(c.inner.x as f32, c.inner.y as f32) * way
}

/// The handle of the selection: one shape alone that is no text (Properties rounds the letters) and big enough on the screen.
pub(crate) fn handle<H: EditorHost + ?Sized>(h: &H, o: Pos2) -> Option<Handle> {
    let ed = h.ed();
    if ed.tool != Tool::Select || ed.locked || ed.bend.is_some() || ed.sel.len() != 1 {
        return None;
    }
    let s = *parts_of(h, &ed.sel).first()?;
    let was = s.rounded_from().map_or(&s.kind, |r| &r.kind);
    let b = s.bounds()?;
    if matches!(was, Kind::Text(_)) || (b.width().min(b.height()) as f32) * ed.view.zoom < ROOM {
        return None;
    }
    let corner = corner_of(s)?;
    Some(Handle { at: place(h, o, &corner, s.corner_radius().min(most(&[s]))), corner })
}

/// Is the handle under the mouse?
pub(crate) fn hit(at: &Option<Handle>, mouse: Pos2) -> bool {
    at.is_some_and(|k| k.at.distance(mouse) <= HANDLE_R + 3.0)
}

/// The handle was taken at `mouse`.
pub(crate) fn grab<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2, k: Handle) {
    let sel = h.ed().sel.clone();
    let (from, top) = {
        let parts = parts_of(h, &sel);
        let top = most(&parts);
        (common(&parts).unwrap_or(0.0).min(top), top)
    };
    let grab = h.s2w(o, mouse);
    h.ed_mut().drag = Some(Drag::Round { grab, corner: k.corner, from, most: top });
    h.ed_mut().round_live = Some(RoundLive { radius: from, sel, handle: true });
}

/// The handle is held at `mouse`.
pub(crate) fn drag<H: EditorHost + ?Sized>(h: &mut H, o: Pos2, mouse: Pos2, steps: bool) {
    let Some(Drag::Round { grab, corner, from, most }) = h.ed().drag.clone() else { return };
    let (zoom, moved) = (h.ed().view.zoom as f64, mouse - h.w2s(o, grab));
    let way = moved.x as f64 * corner.inner.x + moved.y as f64 * corner.inner.y;
    let r = from + way / (corner.reach * zoom);
    // Round numbers that are still finer than the hand.
    let step = if steps { 1.0 } else if zoom < 30.0 { 0.1 } else { 0.01 };
    let r = if r * zoom < 2.0 { 0.0 } else { ((r / step).round() * step).clamp(0.0, most) };
    if let Some(l) = &mut h.ed_mut().round_live {
        l.radius = r;
    }
}

/// The handle was let go: the corners are rounded.
pub(crate) fn release<H: EditorHost + ?Sized>(h: &mut H) {
    h.ed_mut().drag = None;
    if let Some(l) = h.ed_mut().round_live.take() {
        commit(h, &l.sel, l.radius);
    }
}

/// Give up the radius that is being dragged; false when there is none.
pub(crate) fn cancel<H: EditorHost + ?Sized>(h: &mut H) -> bool {
    if !matches!(h.ed().drag, Some(Drag::Round { .. })) {
        return false;
    }
    h.ed_mut().drag = None;
    h.ed_mut().round_live = None;
    true
}

/// Sharp corners again (a double click on the handle).
pub(crate) fn sharp<H: EditorHost + ?Sized>(h: &mut H) {
    h.ed_mut().drag = None;
    h.ed_mut().round_live = None;
    let sel = h.ed().sel.clone();
    commit(h, &sel, 0.0);
}

/// The handle, and while it is held the radius.
pub(crate) fn paint<H: EditorHost + ?Sized>(h: &H, painter: &egui::Painter, o: Pos2, at: &Option<Handle>, mouse: Option<Pos2>) {
    let ink = theme::accent();
    let held = match (&h.ed().drag, &h.ed().round_live) {
        (Some(Drag::Round { corner, .. }), Some(l)) => Some((Handle { at: place(h, o, corner, l.radius), corner: *corner }, l.radius)),
        (Some(_), _) => return,
        _ => None,
    };
    let Some(k) = held.map(|(k, _)| k).or(*at) else { return };
    let strong = held.is_some() || mouse.is_some_and(|m| hit(at, m));
    let (fill, line) = if strong { (ink, Color32::WHITE) } else { (Color32::WHITE, ink) };
    painter.circle(k.at, HANDLE_R, fill, Stroke::new(1.5, ink));
    // A little rounded corner, turned the way of the one it is for.
    let inner = egui::vec2(k.corner.inner.x as f32, k.corner.inner.y as f32);
    let side = egui::vec2(-inner.y, inner.x);
    let bow: Vec<Pos2> = (0..=8).map(|i| (i as f32 / 4.0 - 1.0) * 1.1).map(|a| k.at + inner * (1.6 - a.cos() * 3.4) + side * (a.sin() * 3.6)).collect();
    painter.add(egui::Shape::line(bow, Stroke::new(1.5, line)));
    if let Some((k, r)) = held {
        let decimals = if h.ed().view.zoom < 30.0 { 1 } else { 2 };
        let text = painter.layout_no_wrap(format!("R {}", fmt_len(h.units(), r, decimals)), egui::FontId::proportional(13.0), theme::text());
        let b = egui::Rect::from_min_size(k.at + egui::vec2(HANDLE_R + 9.0, -text.size().y / 2.0), text.size());
        painter.rect(b.expand2(egui::vec2(5.0, 2.0)), 3.0, theme::panel(), Stroke::new(1.0, ink), egui::StrokeKind::Middle);
        painter.galley(b.min, text, theme::text());
    }
}

/// What to say when the mouse rests on the handle.
pub(crate) fn handle_hint() -> &'static str {
    tr(HANDLE_HINT)
}

// ---- Properties and the window ----

/// The section *Round corners* of Properties.
pub(crate) fn section<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui) {
    settle(h, ui.ctx());
    if h.ed().locked {
        return;
    }
    let parts = parts_of(h, &h.ed().sel);
    let round = parts.iter().any(|s| s.rounded_from().is_some());
    // A circle or a picture has no corners.
    if !round && parts.iter().all(|s| matches!(s.kind, Kind::Ellipse { .. })) {
        return;
    }
    let live = h.ed().round_live.as_ref().map(|l| l.radius);
    let (was, top) = (live.or(common(&parts)).unwrap_or(0.0), most(&parts));
    if top <= 1e-6 {
        return;
    }
    let units = h.units();
    ui.separator();
    crate::widgets::section_title(ui, "square-round-corner", &tr("Round corners"));
    let (mut slid, mut typed, mut none) = (was.min(top), was, false);
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 150.0).clamp(60.0, 220.0);
        ui.add(egui::Slider::new(&mut slid, 0.0..=top).show_value(false)).on_hover_text(tr(RADIUS_HINT));
        drag_len(ui, units, &mut typed, 0.1, Some((0.0, top.max(was)))).on_hover_text(tr(RADIUS_HINT));
        none = ui.add_enabled(round || live.is_some(), egui::Button::new("0")).on_hover_text(tr("Sharp corners")).clicked();
    });
    let new = if none {
        0.0
    } else if slid != was.min(top) {
        // Tenths of a millimetre, or finer on a small shape.
        let step = if top < 2.0 { 0.01 } else { 0.1 };
        ((slid / step).round() * step).min(top)
    } else {
        typed
    };
    if none || new != was {
        let sel = h.ed().sel.clone();
        h.ed_mut().round_live = Some(RoundLive { radius: new, sel, handle: false });
    }
}

/// Open the window, with the radius the selection has.
pub fn open<H: EditorHost + ?Sized>(h: &mut H) {
    let r = common(&parts_of(h, &h.ed().sel)).filter(|r| *r > 0.0);
    let ed = h.ed_mut();
    ed.fillet_radius = r.unwrap_or(ed.fillet_radius);
    ed.show_round = true;
}

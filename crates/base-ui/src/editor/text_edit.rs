//! Typing a text where it lies: the text tool puts a cursor on the work area, not a word to be typed over. The keys, the clipboard
//! and the input methods of other scripts are those of a text field of egui that is there but not seen; the cursor and what is
//! selected are drawn here, at the letters of the drawing.
//!
//! The text is edited as long as the text tool is on and the text is selected. One that has no letters then goes by itself.
use super::{EditorHost, Tool};
use crate::theme;
use base_core::geom::Pt;
use base_core::scene::{Kind, Shape};
use base_core::text::{carets, Caret, TextData};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Color32, Pos2, Stroke};

/// The text that is typed on the work area.
#[derive(Clone, Debug, PartialEq)]
pub struct TextEditing {
    pub id: u64,
    /// Just put there, and no letter was typed yet: there is nothing to undo.
    pub fresh: bool,
    /// Where the mouse began to select letters.
    anchor: Option<usize>,
    /// The cursor as it was seen last, and since when: it is lit while it moves.
    seen: (usize, usize),
    moved_at: f64,
}

fn field_id(id: u64) -> egui::Id {
    egui::Id::unique(("text on the work area", id))
}

fn text_of<H: EditorHost + ?Sized>(h: &H, id: u64) -> Option<(&Shape, &TextData)> {
    let s = h.scene().shape(id)?;
    match &s.kind {
        Kind::Text(t) if !s.locked => Some((s, t)),
        _ => None,
    }
}

/// A text without a letter to see.
pub(crate) fn blank(k: &Kind) -> bool {
    matches!(k, Kind::Text(t) if t.text.trim().is_empty())
}

/// Start typing in the text `id`, with the cursor at its end.
pub(crate) fn start<H: EditorHost + ?Sized>(h: &mut H, id: u64, fresh: bool) {
    finish(h);
    h.ed_mut().tool = Tool::Text;
    h.ed_mut().sel = vec![id];
    h.ed_mut().text_edit = Some(TextEditing { id, fresh, anchor: None, seen: (usize::MAX, 0), moved_at: 0.0 });
    h.ed_mut().focus_text = true;
}

/// The typing is over: a text without letters goes.
pub(crate) fn finish<H: EditorHost + ?Sized>(h: &mut H) {
    let Some(e) = h.ed_mut().text_edit.take() else { return };
    if h.scene().shape(e.id).is_none_or(|s| !blank(&s.kind)) {
        return;
    }
    h.scene_mut().shapes.retain(|s| s.id != e.id);
    h.ed_mut().sel.retain(|i| *i != e.id);
    if e.fresh {
        // As if it had never been put there.
        h.drop_checkpoint();
    }
    h.touch();
}

/// Escape while a text is typed: the typing is over, the text stays selected. False when none is.
pub(crate) fn cancel<H: EditorHost + ?Sized>(h: &mut H) -> bool {
    if h.ed().text_edit.is_none() {
        return false;
    }
    finish(h);
    h.ed_mut().tool = Tool::Select;
    true
}

/// For every frame: the typing ends with another tool or another selection, and a text without letters that is not selected any more
/// is taken away.
pub(crate) fn settle<H: EditorHost + ?Sized>(h: &mut H) {
    if let Some(e) = &h.ed().text_edit {
        if h.ed().tool != Tool::Text || h.ed().sel[..] != [e.id] || text_of(h, e.id).is_none() {
            finish(h);
        }
    }
    let sel = &h.ed().sel;
    let stray = |s: &Shape| blank(&s.kind) && !s.locked && !sel.contains(&s.id);
    if h.scene().shapes.iter().any(stray) {
        let gone: Vec<u64> = h.scene().shapes.iter().filter(|s| stray(s)).map(|s| s.id).collect();
        h.scene_mut().shapes.retain(|s| !gone.contains(&s.id));
    }
}

/// The text under `p` (millimetres) to type in.
pub(crate) fn text_at<H: EditorHost + ?Sized>(h: &H, p: Pt) -> Option<u64> {
    let near = 4.0 / h.ed().view.zoom.max(1e-6) as f64;
    h.scene().shapes.iter().rev().filter(|s| h.layer_visible(s.layer) && text_of(h, s.id).is_some()).find(|s| {
        s.bounds().is_some_and(|b| p.x >= b.min.x - near && p.x <= b.max.x + near && p.y >= b.min.y - near && p.y <= b.max.y + near)
    }).map(|s| s.id)
}

/// The place between two letters nearest to `p`.
fn caret_near<H: EditorHost + ?Sized>(h: &H, id: u64, p: Pt) -> usize {
    let Some((s, t)) = text_of(h, id) else { return 0 };
    let off = |c: &Caret| {
        let (a, b) = (s.xf.apply(c.foot), s.xf.apply(c.head));
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let k = (((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
        p.dist(Pt::new(a.x + k * dx, a.y + k * dy))
    };
    carets(t).iter().map(off).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |x| x.0)
}

/// Put the cursor at `to`, with the letters from `from` selected.
fn select(ctx: &egui::Context, id: u64, from: usize, to: usize) {
    let mut st = TextEditState::load(ctx, field_id(id)).unwrap_or_default();
    st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(from), CCursor::new(to))));
    st.store(ctx, field_id(id));
}

/// Type in the text `id`, the cursor where the mouse is (a double click on it with the select tool, a click with the text tool).
pub(crate) fn open_at<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context, id: u64, p: Pt) {
    if h.ed().text_edit.as_ref().is_none_or(|e| e.id != id) {
        start(h, id, false);
    }
    let at = caret_near(h, id, p);
    select(ctx, id, at, at);
    h.ed_mut().focus_text = true;
}

/// The mouse with the text tool: a click on a text puts the cursor in it, a drag selects its letters, a click elsewhere starts a new
/// text.
pub(crate) fn mouse<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context, resp: &egui::Response, o: Pos2, press: Option<Pos2>, at: Option<Pos2>) {
    use egui::PointerButton::Primary;
    if resp.drag_started_by(Primary) {
        if let Some(p) = press.map(|m| h.s2w(o, m)) {
            if let Some(id) = text_at(h, p) {
                open_at(h, ctx, id, p);
                let from = caret_near(h, id, p);
                if let Some(e) = &mut h.ed_mut().text_edit {
                    e.anchor = Some(from);
                }
            }
        }
    }
    let anchor = h.ed().text_edit.as_ref().and_then(|e| e.anchor.map(|a| (e.id, a)));
    if let (Some((id, from)), Some(m)) = (anchor, at) {
        let to = caret_near(h, id, h.s2w(o, m));
        select(ctx, id, from, to);
        if !resp.dragged_by(Primary) {
            if let Some(e) = &mut h.ed_mut().text_edit {
                e.anchor = None;
            }
        }
    } else if resp.clicked_by(Primary) {
        if let Some(m) = at {
            let p = h.s2w(o, m);
            match text_at(h, p) {
                Some(id) => open_at(h, ctx, id, p),
                None => {
                    finish(h);
                    let p = h.snapped(p);
                    h.place_text(p);
                }
            }
        }
    }
}

/// Take the keys of this frame into the text and draw the cursor.
pub(crate) fn run<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui, painter: &egui::Painter, o: Pos2) {
    let Some(e) = h.ed().text_edit.clone() else {
        // Emptied in Properties with another tool: where the letters will come is shown all the same.
        if let [id] = h.ed().sel[..] {
            if let Some((s, t)) = text_of(h, id).filter(|x| blank(&x.0.kind)) {
                caret(h, painter, o, s, &carets(t)[0], 1.0);
            }
        }
        return;
    };
    let Some((s, orig)) = text_of(h, e.id) else { return };
    let (s, orig, ctx) = (s.clone(), orig.clone(), ui.ctx().clone());
    let field = field_id(e.id);
    let mut st = TextEditState::load(&ctx, field).unwrap_or_default();
    if st.cursor.char_range().is_none() {
        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(orig.text.chars().count()))));
        st.clone().store(&ctx, field);
    }
    // The keyboard comes back here from wherever it was left: a button of Properties, a list of fonts.
    let free = ctx.memory(|m| m.focused().is_none()) && !ctx.input(|i| i.pointer.any_down());
    if h.ed().focus_text || free {
        ctx.memory_mut(|m| m.request_focus(field));
        h.ed_mut().focus_text = false;
    }
    let has_keys = ctx.memory(|m| m.has_focus(field));
    let mark = |st: &TextEditState, n: usize| st.cursor.char_range().map_or((n, n), |r| (r.secondary.index.0.min(n), r.primary.index.0.min(n)));
    let places = carets(&orig);
    let now_at = h.w2s(o, s.xf.apply(places[mark(&st, places.len() - 1).1].foot));

    // The field itself: letters four points high and without a colour, at the cursor, so that the window of an input method opens there.
    let mut text = orig.text.clone();
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(now_at, egui::vec2(4000.0, 4000.0))));
    inner.set_clip_rect(egui::Rect::from_center_size(now_at, egui::Vec2::splat(1.0)));
    inner.visuals_mut().text_cursor.stroke.color = Color32::TRANSPARENT;
    inner.visuals_mut().text_cursor.blink = false;
    inner.visuals_mut().selection.bg_fill = Color32::TRANSPARENT;
    let edit = egui::TextEdit::multiline(&mut text).id(field).frame(egui::Frame::NONE).font(egui::FontId::proportional(4.0)).text_color(Color32::TRANSPARENT);
    inner.add(edit.desired_rows(1).desired_width(f32::INFINITY));

    if text != orig.text {
        super::text_ui::change(h, e.id, TextData { text, ..orig.clone() }, false, ctx.input(|i| i.time));
        ctx.request_repaint();
    }
    let Some((s, t)) = text_of(h, e.id).map(|(s, t)| (s.clone(), t.clone())) else { return };
    let places = carets(&t);
    let (from, to) = mark(&TextEditState::load(&ctx, field).unwrap_or_default(), places.len() - 1);
    // The selected letters: a field from each place to the next one on the same line.
    let newline: Vec<bool> = t.text.chars().map(|c| c == '\n').collect();
    for i in from.min(to)..from.max(to) {
        if !newline[i] {
            let c = [places[i].foot, places[i].head, places[i + 1].head, places[i + 1].foot].map(|p| h.w2s(o, s.xf.apply(p)));
            painter.add(egui::Shape::convex_polygon(c.to_vec(), theme::accent().gamma_multiply(0.3), Stroke::NONE));
        }
    }
    // The cursor: lit for a while after it moved, then it blinks; weak while the keys go somewhere else.
    let now = ctx.input(|i| i.time);
    let mut moved_at = e.moved_at;
    if e.seen != (from, to) || text_changed(&orig, &t) {
        moved_at = now;
        if let Some(e) = &mut h.ed_mut().text_edit {
            (e.seen, e.moved_at) = ((from, to), now);
        }
    }
    if !has_keys || !ctx.input(|i| i.focused) {
        caret(h, painter, o, &s, &places[to], 0.4);
        return;
    }
    const HALF: f64 = 0.53;
    let phase = (now - moved_at).rem_euclid(2.0 * HALF);
    if phase < HALF {
        caret(h, painter, o, &s, &places[to], 1.0);
    }
    ctx.request_repaint_after_secs((HALF - phase % HALF) as f32 + 0.01);
}

fn text_changed(a: &TextData, b: &TextData) -> bool {
    a.text != b.text
}

/// Draw the cursor `c` of the text `s`.
fn caret<H: EditorHost + ?Sized>(h: &H, painter: &egui::Painter, o: Pos2, s: &Shape, c: &Caret, strength: f32) {
    let at = |p: Pt| h.w2s(o, s.xf.apply(p));
    painter.line_segment([at(c.foot), at(c.head)], Stroke::new(2.0, theme::accent().gamma_multiply(strength)));
}

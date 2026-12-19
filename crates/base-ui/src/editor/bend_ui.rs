//! The window that bends the selection into an arc: an angle (or the radius of the arc), shown on the work area while it is chosen. A
//! text selected alone stays a text with an arc of its own (it is also a field of its properties); everything else becomes curves,
//! bent together as one piece.
use super::EditorHost;
use crate::i18n::tr;
use crate::theme;
use crate::units_ui::drag_len;
use base_core::bend::{box_of, max_angle, Bend};
use base_core::bezier::Contour;
use base_core::geom::{Rect, Xf};
use base_core::scene::{Kind, Shape};
use egui::RichText;

/// What the window holds while it is open.
#[derive(Clone, Debug, PartialEq)]
pub struct BendDlg {
    pub angle: f64,
    /// The selection the angle was set for; another one starts with its own.
    sel: Vec<u64>,
}

/// What an angle means, beside the fields that set it.
pub const ANGLE_HINT: &str = "Above 0 the middle goes up (an arch), below 0 it goes down (a smile); 0 is straight.";

/// The angle the window starts with for shapes that are straight.
const START: f64 = 60.0;

/// The selected shapes that can be bent: not locked, no pictures, no nesting areas.
fn parts<H: EditorHost + ?Sized>(h: &H) -> Vec<&Shape> {
    let sel: std::collections::HashSet<u64> = h.ed().sel.iter().copied().collect();
    h.scene().shapes.iter().filter(|s| sel.contains(&s.id) && !s.locked && !s.nest_area && !s.is_image()).collect()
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
    let angle = match parts(h)[..] {
        [Shape { kind: Kind::Text(t), .. }] if t.bend != 0.0 => t.bend,
        _ => START,
    };
    let sel = h.ed().sel.clone();
    h.ed_mut().bend = Some(BendDlg { angle, sel });
}

fn world(s: &Shape) -> Vec<Contour> {
    s.local_contours().iter().map(|c| c.transformed(&s.xf)).collect()
}

/// The shapes of the selection bent by `angle`, with their ids, layers and groups.
fn bent<H: EditorHost + ?Sized>(h: &H, angle: f64) -> Vec<Shape> {
    let parts = parts(h);
    if let [s] = parts[..] {
        if let Kind::Text(t) = &s.kind {
            let mut s = s.clone();
            s.kind = Kind::Text(base_core::text::TextData { bend: angle, ..t.clone() });
            return vec![s];
        }
    }
    let outlines: Vec<Vec<Contour>> = parts.iter().map(|s| world(s)).collect();
    let Some(bend) = outlines.iter().filter_map(|c| box_of(c)).reduce(Rect::union).and_then(|b| Bend::of_box(&b, angle)) else { return vec![] };
    parts
        .into_iter()
        .zip(outlines)
        .map(|(s, cs)| Shape { kind: Kind::Bezier(cs.iter().map(|c| bend.contour(c)).collect()), xf: Xf::IDENTITY, ..s.clone() })
        .collect()
}

/// The bent shapes to draw in place of the selected ones while the window is open.
pub(crate) fn preview<H: EditorHost + ?Sized>(h: &H) -> std::collections::HashMap<u64, Shape> {
    match &h.ed().bend {
        Some(d) => bent(h, d.angle).into_iter().map(|s| (s.id, s)).collect(),
        None => Default::default(),
    }
}

/// How long the line is that becomes the arc, and how far (degrees) it can be bent with the ends down and up.
fn limits<H: EditorHost + ?Sized>(h: &H) -> Option<(f64, f64, f64)> {
    let parts = parts(h);
    if let [Shape { kind: Kind::Text(t), xf, .. }] = parts[..] {
        let (w, down, up) = base_core::text::bend_limits(t)?;
        return Some((w * (xf.a * xf.d - xf.b * xf.c).abs().sqrt(), down, up));
    }
    let b = parts.iter().filter_map(|s| box_of(&world(s))).reduce(Rect::union)?;
    let top = max_angle(b.width(), b.height() / 2.0);
    Some((b.width(), top, top))
}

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
    let Some((length, down, up)) = limits(h).filter(|l| l.0 > 1e-6) else {
        h.ed_mut().bend = None;
        return;
    };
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
        ui.add_space(4.0);
        go = crate::widgets::apply_button(ui, tr("Apply")).clicked();
    });
    if go {
        let made = bent(h, d.angle);
        h.ed_mut().bend = None;
        let changed = made.iter().any(|n| h.scene().shape(n.id) != Some(n));
        if changed {
            h.checkpoint();
            for n in made {
                if let Some(s) = h.scene_mut().unlocked_mut(n.id) {
                    *s = n;
                }
            }
            h.ed_mut().node_sel.clear();
            h.touch();
        }
    } else {
        h.ed_mut().bend = stays.then_some(d);
    }
}

//! The colours of the shapes beside the work area. The colours of the layers are chosen for the work area; the space around it can
//! be of any darkness, and a black line on a nearly black one is not seen. There a colour is made lighter (or darker, on a light
//! background) until it is seen; a shape across the edge has each part in the colour for its background.
use base_core::geom::{Pt, Rect};
use base_core::scene::Shape;
use egui::{Color32, Painter};

/// The least contrast of a line with the space around the work area: a thin line on a dark one needs more of it, and on a light one
/// a pale colour is to stay the colour it is.
fn least_contrast(workspace: Color32) -> f32 {
    if crate::gcode_text_ui::contrast(workspace, Color32::BLACK) < 5.0 { 4.5 } else { 2.0 }
}

/// Where a shape lies, as far as its colour goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// On the work area, or its colour is seen everywhere: the colour of the layer.
    On,
    /// Wholly beside the work area: this colour.
    Beside(Color32),
    /// Across the edge: the colour of the layer on the work area, this one beside it.
    Across(Color32),
}

pub struct OffBed {
    workspace: Color32,
    /// The work area in millimetres and on the screen.
    bed: (f64, f64),
    on_screen: egui::Rect,
    /// The colours asked for in this frame, with what they are beside the work area.
    known: Vec<(Color32, Color32)>,
}

impl OffBed {
    pub fn new(workspace: Color32, bed: (f64, f64), on_screen: egui::Rect) -> OffBed {
        OffBed { workspace, bed, on_screen, known: vec![] }
    }

    /// The colour `c` as it is drawn beside the work area. One that is seen through (a dimmed drawing) stays as it is.
    fn beside(&mut self, c: Color32) -> Color32 {
        if let Some((_, out)) = self.known.iter().find(|(k, _)| *k == c) {
            return *out;
        }
        let out = if c.is_opaque() { crate::gcode_text_ui::readable(c, self.workspace, least_contrast(self.workspace)) } else { c };
        self.known.push((c, out));
        out
    }

    /// Where the shape lies, for its colour `c`.
    pub fn place(&mut self, s: &Shape, c: Color32) -> Place {
        let out = self.beside(c);
        // The box of a shape is asked for only when it matters.
        if out == c {
            return Place::On;
        }
        let Some(Rect { min, max }) = s.bounds() else { return Place::On };
        let (w, h) = self.bed;
        if min.x >= 0.0 && min.y >= 0.0 && max.x <= w && max.y <= h {
            Place::On
        } else if max.x < 0.0 || max.y < 0.0 || min.x > w || min.y > h {
            Place::Beside(out)
        } else {
            Place::Across(out)
        }
    }

    /// The colour of a line that is being drawn from `p`.
    pub fn colour_at(&mut self, p: Pt, c: Color32) -> Color32 {
        let (w, h) = self.bed;
        if (0.0..=w).contains(&p.x) && (0.0..=h).contains(&p.y) { c } else { self.beside(c) }
    }

    /// The painter of the work area only.
    pub fn on(&self, painter: &Painter) -> Painter {
        painter.with_clip_rect(self.on_screen.intersect(painter.clip_rect()))
    }

    /// The painters of what is seen beside the work area: above, below, left and right of it.
    pub fn around(&self, painter: &Painter) -> Vec<Painter> {
        let (a, b) = (painter.clip_rect(), self.on_screen);
        let (top, bottom) = (b.min.y.clamp(a.min.y, a.max.y), b.max.y.clamp(a.min.y, a.max.y));
        [
            egui::Rect::from_min_max(a.min, egui::pos2(a.max.x, top)),
            egui::Rect::from_min_max(egui::pos2(a.min.x, bottom), a.max),
            egui::Rect::from_min_max(egui::pos2(a.min.x, top), egui::pos2(b.min.x.min(a.max.x), bottom)),
            egui::Rect::from_min_max(egui::pos2(b.max.x.max(a.min.x), top), egui::pos2(a.max.x, bottom)),
        ].into_iter().filter(|r| r.is_positive()).map(|r| painter.with_clip_rect(r)).collect()
    }

    /// What a shape of the colour `c` is drawn with: the painters, each with its colour.
    pub fn passes(&mut self, painter: &Painter, s: &Shape, c: Color32) -> Vec<(Painter, Color32)> {
        match self.place(s, c) {
            Place::On => vec![(painter.clone(), c)],
            Place::Beside(out) => vec![(painter.clone(), out)],
            Place::Across(out) => std::iter::once((self.on(painter), c)).chain(self.around(painter).into_iter().map(|p| (p, out))).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gcode_text_ui::contrast;
    use base_core::geom::Xf;
    use base_core::scene::{Kind, Scene};

    fn off(workspace: Color32) -> OffBed {
        OffBed::new(workspace, (100.0, 50.0), egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(100.0, 50.0)))
    }

    fn at(x: f64, y: f64) -> Shape {
        let mut s = Scene::default();
        s.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(x, y));
        s.shapes.remove(0)
    }

    #[test]
    fn a_dark_line_beside_the_work_area_is_seen_on_a_dark_background_and_a_light_one_on_a_light() {
        let ink = Color32::from_rgb(0x20, 0x20, 0x30);
        for (c, workspace) in [(ink, Color32::from_rgb(0x0d, 0x0d, 0x0f)), (Color32::BLACK, Color32::BLACK), (Color32::from_rgb(0xff, 0xee, 0x60), Color32::from_gray(0xee))] {
            let mut o = off(workspace);
            assert_eq!(o.place(&at(10.0, 10.0), c), Place::On);
            let Place::Beside(out) = o.place(&at(10.0, 80.0), c) else { panic!("beside") };
            assert!(contrast(out, workspace) >= least_contrast(workspace), "{c:?} on {workspace:?}: {out:?}");
            assert_eq!(o.place(&at(95.0, 10.0), c), Place::Across(out));
            assert_eq!((o.colour_at(Pt::new(5.0, 5.0), c), o.colour_at(Pt::new(-5.0, 5.0), c)), (c, out));
        }
        // What is seen already stays in the colour of its layer, and a dimmed drawing stays dim.
        assert_eq!(off(Color32::WHITE).place(&at(10.0, 80.0), ink), Place::On);
        assert_eq!(off(Color32::BLACK).place(&at(10.0, 80.0), ink.gamma_multiply(0.25)), Place::On);
    }

    #[test]
    fn the_painters_around_the_work_area_cover_all_of_the_rest_once() {
        let ctx = egui::Context::default();
        let view = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0));
        let painter = Painter::new(ctx, egui::LayerId::background(), view);
        let area = |r: egui::Rect| r.width() * r.height();
        // In the middle, half out of sight, out of sight, and larger than the view.
        for bed in [[20.0, 20.0, 120.0, 70.0], [-30.0, 40.0, 50.0, 160.0], [300.0, 10.0, 400.0, 60.0], [10.0, -90.0, 60.0, -20.0], [-10.0, -10.0, 500.0, 500.0]] {
            let bed = egui::Rect::from_min_max(egui::pos2(bed[0], bed[1]), egui::pos2(bed[2], bed[3]));
            let o = OffBed::new(Color32::BLACK, (1.0, 1.0), bed);
            let parts: Vec<egui::Rect> = o.around(&painter).iter().map(|p| p.clip_rect()).collect();
            let seen = bed.intersect(view);
            let on = if seen.is_positive() { area(seen) } else { 0.0 };
            assert!((parts.iter().map(|r| area(*r)).sum::<f32>() + on - area(view)).abs() < 0.1, "{bed:?}: {parts:?}");
            assert!(parts.iter().all(|r| !r.intersect(bed).is_positive() && view.contains_rect(*r)), "{bed:?}: {parts:?}");
        }
    }
}

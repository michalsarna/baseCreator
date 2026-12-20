//! Lines of many short pieces (the moves of a program) drawn as few shapes, so that a program of hundreds of thousands of moves does
//! not hold the picture up: see [`Lines`].
use egui::{Pos2, Rect, Shape, Stroke};

/// Lines of many short moves drawn as few shapes: moves that follow each other in the same stroke are one polyline, points closer
/// than half a pixel to the last one kept are left out, and what lies wholly outside `clip` is not drawn. A program of hundreds of
/// thousands of moves is then as many points as the picture can show, not a shape for every move.
pub struct Lines {
    shapes: Vec<Shape>,
    pts: Vec<Pos2>,
    /// The end of the last move, when it was not kept (too close to the last point kept).
    pending: Option<Pos2>,
    /// The way of the last piece kept, and how far to its sides (sideways over along) the next point may lie so that every point left
    /// out on it stays within [`Lines::OFF`].
    way: egui::Vec2,
    sides: (f32, f32),
    stroke: Stroke,
    dashed: bool,
    clip: Rect,
}

impl Lines {
    /// The smallest distance (in points) between two points kept.
    const MIN_STEP: f32 = 0.5;
    /// How far (in points) a point that is left out may lie from the line drawn.
    const OFF: f32 = 0.2;

    /// More rapid moves than this are drawn plain: hundreds of dashes for each of thousands of moves would hold the picture up.
    pub const MAX_DASHED: usize = 2_000;

    pub fn new(clip: Rect) -> Lines {
        Lines { shapes: vec![], pts: vec![], pending: None, way: egui::Vec2::ZERO, sides: (0.0, 0.0), stroke: Stroke::NONE, dashed: false, clip: clip.expand(4.0) }
    }

    /// The end of the polyline that is being made.
    fn end(&self) -> Option<Pos2> {
        self.pending.or_else(|| self.pts.last().copied())
    }

    /// A piece from `a` to `b`, plain or dashed.
    pub fn add(&mut self, a: Pos2, b: Pos2, stroke: Stroke, dashed: bool) {
        // Wholly on one side of the picture: not seen.
        let c = self.clip;
        if (a.x < c.min.x && b.x < c.min.x) || (a.x > c.max.x && b.x > c.max.x) || (a.y < c.min.y && b.y < c.min.y) || (a.y > c.max.y && b.y > c.max.y) {
            self.flush();
            return;
        }
        let follows = stroke == self.stroke && dashed == self.dashed && self.end().is_some_and(|e| (e - a).length_sq() < 0.01);
        if !follows {
            self.flush();
            self.stroke = stroke;
            self.dashed = dashed;
            self.pts.push(a);
        }
        if self.pts.last().is_some_and(|l| (*l - b).length() < Self::MIN_STEP) {
            self.pending = Some(b);
            return;
        }
        self.pending = None;
        // Points on a straight line (within a fifth of a pixel, going on the same way) are one piece: a straight run of many moves.
        // Every point left out counts, not only the last one, or a gentle curve of many short pieces became a polygon.
        let n = self.pts.len();
        if n >= 2 {
            let (p0, p1) = (self.pts[n - 2], self.pts[n - 1]);
            let d = b - p0;
            let along = d.dot(self.way);
            if along >= (p1 - p0).dot(self.way) && along > 0.0 {
                let side = (d.y * self.way.x - d.x * self.way.y) / along;
                if side >= self.sides.0 && side <= self.sides.1 {
                    let off = Self::OFF / along;
                    self.sides = (self.sides.0.max(side - off), self.sides.1.min(side + off));
                    self.pts[n - 1] = b;
                    return;
                }
            }
            // A turn back sharper than 120°: a new line from the corner. The joint of a line drawn by egui is a mitre without a
            // limit, so a sharp turn back (the end of a raster row, a spike of a traced outline) made a long spike far off the line.
            let (u, v) = (p1 - p0, b - p1);
            let (lu, lv) = (u.length(), v.length());
            if lu > 1e-6 && lv > 1e-6 && u.dot(v) / (lu * lv) < -0.5 {
                self.flush();
                self.pts.push(p1);
            }
        }
        if let Some(a) = self.pts.last() {
            let d = b - *a;
            self.way = d.normalized();
            self.sides = (-Self::OFF / d.length(), Self::OFF / d.length());
        }
        self.pts.push(b);
    }

    /// Every piece of a path given as points.
    pub fn add_path(&mut self, pts: &[Pos2], stroke: Stroke, dashed: bool) {
        for w in pts.windows(2) {
            self.add(w[0], w[1], stroke, dashed);
        }
    }

    fn flush(&mut self) {
        if let Some(p) = self.pending.take() {
            self.pts.push(p);
        }
        if self.pts.len() >= 2 {
            let pts = std::mem::take(&mut self.pts);
            if self.dashed {
                self.shapes.extend(dashed(self.clip, &pts, self.stroke, 5.0, 4.0));
            } else {
                self.shapes.push(Shape::line(pts, self.stroke));
            }
        }
        self.pts.clear();
    }

    /// The shapes, onto the painter.
    pub fn paint(self, painter: &egui::Painter) {
        painter.extend(self.shapes());
    }

    /// The shapes made.
    pub fn shapes(mut self) -> Vec<Shape> {
        self.flush();
        self.shapes
    }
}

/// Can these lines be drawn dashed, or would it be more dashes than a smooth picture has room for? Every dash is a shape of its own;
/// thousands of them hold up the dragging of what lies among them, and so close together they are not seen as dashes anyway.
pub fn few_dashes<'a>(clip: Rect, lines: impl IntoIterator<Item = &'a [Pos2]>, dash: f32, gap: f32) -> bool {
    let reach = clip.width() + clip.height();
    let mut room = 1500.0;
    for pts in lines {
        for w in pts.windows(2) {
            if Rect::from_two_pos(w[0], w[1]).intersects(clip) {
                // A piece shorter than a dash is a shape too.
                room -= (w[0].distance(w[1]).min(reach) / (dash + gap)).max(0.1);
            }
        }
        if room < 0.0 {
            return false;
        }
    }
    true
}

/// A dashed line with the dashes in `clip` only: zoomed in far, a side of a frame is a million pixels long and a hundred thousand
/// dashes. The dashes stay where they are when the picture is moved.
pub fn dashed(clip: Rect, pts: &[Pos2], stroke: Stroke, dash: f32, gap: f32) -> Vec<Shape> {
    let clip = clip.expand(stroke.width + 2.0);
    if pts.iter().all(|p| clip.contains(*p)) {
        return Shape::dashed_line(pts, stroke, dash, gap);
    }
    let mut out = vec![];
    for w in pts.windows(2) {
        let (a, d) = (w[0], w[1] - w[0]);
        let len = d.length();
        // The part of the piece that is in the rectangle, from 0 to 1 (Liang and Barsky).
        let (mut from, mut to) = (0.0f32, 1.0f32);
        for (p, q) in [(-d.x, a.x - clip.min.x), (d.x, clip.max.x - a.x), (-d.y, a.y - clip.min.y), (d.y, clip.max.y - a.y)] {
            if p == 0.0 {
                if q < 0.0 {
                    to = -1.0;
                }
            } else if p < 0.0 {
                from = from.max(q / p);
            } else {
                to = to.min(q / p);
            }
        }
        if from >= to || len <= 0.0 {
            continue;
        }
        // From the beginning of a dash, counted from the beginning of the piece.
        let step = dash + gap;
        let start = ((from * len / step).floor() * step / len).clamp(0.0, 1.0);
        out.extend(Shape::dashed_line(&[a + d * start, a + d * to], stroke, dash, gap));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the dashes in sight are made, in the same places as without the cut.
    #[test]
    fn a_dashed_line_far_longer_than_the_window_has_the_dashes_in_sight_only() {
        let clip = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let st = Stroke::new(1.0, egui::Color32::RED);
        let ends = |v: &[Shape]| -> Vec<(f32, f32)> {
            v.iter().filter_map(|s| if let Shape::LineSegment { points, .. } = s { Some((points[0].x, points[1].x)) } else { None }).collect()
        };
        let long = [Pos2::new(-900.0, 100.0), Pos2::new(1_000_000.0, 100.0)];
        let cut = ends(&dashed(clip, &long, st, 5.0, 4.0));
        assert!((88..95).contains(&cut.len()), "{}", cut.len());
        let whole = ends(&Shape::dashed_line(&[long[0], Pos2::new(900.0, 100.0)], st, 5.0, 4.0));
        for (a, b) in &cut[1..cut.len() - 1] {
            assert!(whole.iter().any(|w| (w.0 - a).abs() < 0.2 && (w.1 - b).abs() < 0.2), "{a} {b}");
        }
        assert!(dashed(clip, &[Pos2::new(-900.0, -100.0), Pos2::new(900.0, -100.0)], st, 5.0, 4.0).is_empty());
        assert!(!dashed(clip, &[Pos2::new(-100.0, 300.0), Pos2::new(400.0, 900.0)], st, 5.0, 4.0).is_empty(), "a slanted one that crosses the corner");
    }
    use egui::Color32;

    /// A few frames are dashed, thousands are not; what is out of sight does not count.
    #[test]
    fn thousands_of_dashes_are_not_made() {
        let clip = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let frame = |x: f32| vec![Pos2::new(x, 10.0), Pos2::new(x + 100.0, 10.0), Pos2::new(x + 100.0, 90.0), Pos2::new(x, 90.0), Pos2::new(x, 10.0)];
        let many: Vec<Vec<Pos2>> = (0..400).map(|i| frame(i as f32)).collect();
        assert!(few_dashes(clip, many[..5].iter().map(|v| &v[..]), 4.0, 3.0));
        assert!(!few_dashes(clip, many.iter().map(|v| &v[..]), 4.0, 3.0));
        let away: Vec<Vec<Pos2>> = (0..400).map(|i| frame(2000.0 + i as f32)).collect();
        assert!(few_dashes(clip, away.iter().map(|v| &v[..]), 4.0, 3.0));
    }

    /// Moves that follow each other are one polyline; a straight run is one piece, the corners stay, points that are too close are
    /// left out and what is out of sight is not drawn.
    #[test]
    fn many_short_moves_are_few_lines() {
        let clip = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let st = Stroke::new(1.0, Color32::RED);
        let mut l = Lines::new(clip);
        // A straight row of a thousand moves a tenth of a pixel to 0.6 pixels long, then a corner and a short way down.
        let mut x = 10.0;
        for k in 0..1000 {
            let step = if k % 2 == 0 { 0.1 } else { 0.6 };
            l.add(Pos2::new(x, 100.0), Pos2::new(x + step, 100.0), st, false);
            x += step;
        }
        for k in 0..10 {
            l.add(Pos2::new(x, 100.0 + k as f32), Pos2::new(x, 101.0 + k as f32), st, false);
        }
        // Another colour, and a move wholly out of sight.
        l.add(Pos2::new(x, 110.0), Pos2::new(x + 5.0, 110.0), Stroke::new(1.0, Color32::BLUE), false);
        l.add(Pos2::new(-50.0, -50.0), Pos2::new(-10.0, -60.0), st, false);
        l.flush();
        assert_eq!(l.shapes.len(), 2, "one line for each stroke: {:?}", l.shapes);
        let Shape::Path(p) = &l.shapes[0] else { panic!("a polyline") };
        assert_eq!(p.points.len(), 3, "the row, the corner and the end: {:?}", p.points);
        assert_eq!(p.points[0], Pos2::new(10.0, 100.0));
        assert!((p.points[1].x - x).abs() < 1e-3 && (p.points[2].y - 110.0).abs() < 1e-3);
    }

    /// A gentle curve of many short pieces stays a curve: no point of it is further from the line drawn than a fraction of a pixel.
    #[test]
    fn a_curve_of_short_pieces_is_not_a_polygon() {
        let clip = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        for (r, step) in [(100.0f32, 0.01f32), (250.0, 0.004), (30.0, 0.03)] {
            let pts: Vec<Pos2> = (0..=(3.0 / step) as usize).map(|k| k as f32 * step).map(|a| Pos2::new(400.0 + r * a.cos(), 300.0 + r * a.sin())).collect();
            let mut l = Lines::new(clip);
            l.add_path(&pts, Stroke::new(1.0, Color32::RED), false);
            let shapes = l.shapes();
            let [Shape::Path(p)] = &shapes[..] else { panic!("a polyline") };
            let off = pts.iter().map(|q| p.points.windows(2).map(|w| {
                let d = w[1] - w[0];
                let t = ((*q - w[0]).dot(d) / d.length_sq()).clamp(0.0, 1.0);
                (w[0] + d * t).distance(*q)
            }).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
            assert!(off < 0.3, "{r}: {off} px off with {} points", p.points.len());
            assert!(p.points.len() < pts.len() / 2, "{r}: still fewer points: {} of {}", p.points.len(), pts.len());
        }
    }

    /// A sharp turn back ends the line and starts a new one at the corner: no joint of a sharp angle, whose mitre made a long spike.
    #[test]
    fn a_sharp_turn_back_starts_a_new_line() {
        let clip = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let st = Stroke::new(1.0, Color32::RED);
        let mut l = Lines::new(clip);
        // There and nearly back (a spike), then a right angle that stays in the same line.
        l.add(Pos2::new(10.0, 10.0), Pos2::new(110.0, 10.0), st, false);
        l.add(Pos2::new(110.0, 10.0), Pos2::new(10.0, 12.0), st, false);
        l.add(Pos2::new(10.0, 12.0), Pos2::new(10.0, 60.0), st, false);
        let shapes = l.shapes();
        assert_eq!(shapes.len(), 2, "{shapes:?}");
        let Shape::Path(second) = &shapes[1] else { panic!("a polyline") };
        assert_eq!(second.points.first(), Some(&Pos2::new(110.0, 10.0)), "the new line starts at the corner");
        assert_eq!(second.points.len(), 3, "the right angle is kept in it");
    }
}

//! Bending outlines into an arc: the line across the middle of the drawing becomes a part of a circle and keeps its length, what is
//! above and below it fans out and in. A text bent like that reads along the arc, with joined letters still joined.
use crate::bezier::{Contour, Node};
use crate::geom::{Pt, Rect};

/// A piece of a curve is at most this much of the arc (radians), so that the bent curve keeps close to the true one.
const PIECE: f64 = std::f64::consts::PI / 18.0;

/// The bend: `x` runs along the arc from `mid.x`, which stays where it is, `y` across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    /// The point that stays where it is: the middle of the line that keeps its length.
    mid: Pt,
    /// The radius of that line, in the units of the drawing; above 0 the middle is the highest point (an arch), below 0 the lowest
    /// (a smile).
    radius: f64,
}

/// The largest angle (degrees, whatever its sign) a drawing `w` wide that reaches `reach` from its middle line can be bent by: a full
/// circle, or less when its inner side would fold over the centre.
pub fn max_angle(w: f64, reach: f64) -> f64 {
    if reach <= 1e-9 { 360.0 } else { (w / reach * 0.98).to_degrees().min(360.0) }
}

impl Bend {
    /// Bend what lies in the box `b` by `angle` degrees round its middle: above 0 the ends go down, below 0 they go up. `None` when
    /// there is nothing to bend (no angle, no width). The angle is kept to what [`max_angle`] allows.
    pub fn of_box(b: &Rect, angle: f64) -> Option<Bend> {
        Bend::new(b, (b.min.y + b.max.y) / 2.0, angle)
    }

    /// As [`Bend::of_box`], with the height `line` of the line that keeps its length.
    pub fn new(b: &Rect, line: f64, angle: f64) -> Option<Bend> {
        let w = b.max.x - b.min.x;
        // The side towards the centre of the circle.
        let reach = if angle > 0.0 { b.max.y - line } else { line - b.min.y };
        let top = max_angle(w, reach);
        let angle = angle.clamp(-top, top);
        (w > 1e-9 && angle.abs() > 1e-3 && angle.is_finite()).then(|| Bend { mid: Pt::new((b.min.x + b.max.x) / 2.0, line), radius: w / angle.to_radians() })
    }

    /// Where a point goes (the drawing runs downwards: `y` grows down).
    pub fn apply(&self, p: Pt) -> Pt {
        let (s, c) = ((p.x - self.mid.x) / self.radius).sin_cos();
        let r = self.radius + self.mid.y - p.y;
        Pt::new(self.mid.x + r * s, self.mid.y + self.radius - r * c)
    }

    /// Where the step `v` from the point `p` goes, as long as it is small.
    fn step(&self, p: Pt, v: Pt) -> Pt {
        let (s, c) = ((p.x - self.mid.x) / self.radius).sin_cos();
        let k = (self.radius + self.mid.y - p.y) / self.radius;
        Pt::new(k * c * v.x - s * v.y, k * s * v.x + c * v.y)
    }

    /// An outline bent: long pieces are cut, straight ones that run along the arc become curves.
    pub fn contour(&self, c: &Contour) -> Contour {
        let n = c.nodes.len();
        if n == 0 {
            return c.clone();
        }
        let mut nodes: Vec<Node> = vec![Node { smooth: c.nodes[0].smooth, ..Node::corner(self.apply(c.nodes[0].p)) }];
        for i in 0..c.seg_count() {
            let [a, mut h1, mut h2, b] = c.seg(i);
            let straight = !c.seg_is_curve(i);
            if straight {
                h1 = Pt::new(a.x + (b.x - a.x) / 3.0, a.y + (b.y - a.y) / 3.0);
                h2 = Pt::new(b.x - (b.x - a.x) / 3.0, b.y - (b.y - a.y) / 3.0);
            }
            let xs = [a.x, h1.x, h2.x, b.x];
            let span = xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min);
            // Straight across the arc stays straight.
            let line = straight && span < 1e-9;
            let k = ((span / self.radius.abs() / PIECE).ceil() as usize).clamp(1, 400);
            for j in 1..=k {
                let (t0, t1) = ((j - 1) as f64 / k as f64, j as f64 / k as f64);
                let (p0, v0) = at(a, h1, h2, b, t0);
                let (p1, v1) = at(a, h1, h2, b, t1);
                let third = (t1 - t0) / 3.0;
                let (q0, q1) = (self.apply(p0), self.apply(p1));
                let (s0, s1) = (self.step(p0, v0), self.step(p1, v1));
                if let Some(last) = nodes.last_mut().filter(|_| !line) {
                    last.hout = Pt::new(q0.x + s0.x * third, q0.y + s0.y * third);
                }
                let hin = if line { q1 } else { Pt::new(q1.x - s1.x * third, q1.y - s1.y * third) };
                nodes.push(Node { p: q1, hin, hout: q1, smooth: if j < k { true } else { c.nodes[(i + 1) % n].smooth } });
            }
        }
        if c.closed && nodes.len() > 1 {
            if let Some(last) = nodes.pop() {
                nodes[0].hin = last.hin;
            }
        }
        Contour { nodes, closed: c.closed }
    }
}

/// The point of a cubic at `t`, and how fast it moves there.
fn at(a: Pt, h1: Pt, h2: Pt, b: Pt, t: f64) -> (Pt, Pt) {
    let u = 1.0 - t;
    let mix = |w: [f64; 4]| Pt::new(w[0] * a.x + w[1] * h1.x + w[2] * h2.x + w[3] * b.x, w[0] * a.y + w[1] * h1.y + w[2] * h2.y + w[3] * b.y);
    (mix([u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t]), mix([-3.0 * u * u, 3.0 * u * u - 6.0 * u * t, 6.0 * u * t - 3.0 * t * t, 3.0 * t * t]))
}

/// The box of outlines (their curves taken closely); `None` for none.
pub fn box_of(cs: &[Contour]) -> Option<Rect> {
    cs.iter().filter_map(|c| c.flatten(0.02).bounds()).reduce(Rect::union)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { min: Pt::new(x0, y0), max: Pt::new(x1, y1) }
    }

    #[test]
    fn the_middle_stays_and_the_ends_go_down_or_up() {
        let b = rect(10.0, 20.0, 110.0, 30.0);
        for angle in [90.0, -90.0, 350.0, 5.0] {
            let bend = Bend::of_box(&b, angle).unwrap();
            let mid = bend.apply(Pt::new(60.0, 25.0));
            assert!(mid.dist(Pt::new(60.0, 25.0)) < 1e-9);
            let (l, r) = (bend.apply(Pt::new(10.0, 25.0)), bend.apply(Pt::new(110.0, 25.0)));
            assert!((l.y - r.y).abs() < 1e-9 && ((l.x + r.x) / 2.0 - 60.0).abs() < 1e-9, "even on both sides");
            assert_eq!(l.y > 25.0, angle > 0.0, "{angle}: above 0 the ends are lower on the page");
            // Up stays up in the middle.
            assert!(bend.apply(Pt::new(60.0, 20.0)).y < mid.y);
        }
        assert!(Bend::of_box(&b, 0.0).is_none());
        assert!(Bend::of_box(&rect(5.0, 0.0, 5.0, 10.0), 90.0).is_none(), "no width");
    }

    #[test]
    fn a_straight_line_becomes_an_arc_of_the_same_length() {
        let b = rect(0.0, 0.0, 100.0, 10.0);
        let line = Contour { nodes: vec![Node::corner(Pt::new(0.0, 5.0)), Node::corner(Pt::new(100.0, 5.0))], closed: false };
        for angle in [180.0, -180.0, 360.0] {
            let bent = Bend::of_box(&b, angle).unwrap().contour(&line);
            let r = 100.0 / angle.to_radians();
            let centre = Pt::new(50.0, 5.0 + r);
            let p = bent.flatten(0.001);
            assert!((p.length() - 100.0).abs() < 0.05, "{}", p.length());
            assert!(p.pts.iter().all(|q| (q.dist(centre) - r.abs()).abs() < 0.005), "on the circle");
        }
    }

    #[test]
    fn a_bent_curve_lies_where_its_points_go() {
        let c = Contour::ellipse(80.0, 12.0);
        let b = rect(0.0, 0.0, 80.0, 12.0);
        let bend = Bend::of_box(&b, -120.0).unwrap();
        let bent = bend.contour(&c);
        assert!(bent.closed && bent.nodes.len() < 40, "{} nodes", bent.nodes.len());
        let fine = bent.flatten(0.001);
        for p in c.flatten(0.001).pts {
            assert!(fine.dist_to(bend.apply(p)) < 0.01);
        }
        // Closed without a doubled node.
        assert!(bent.nodes[0].p.dist(bent.nodes[bent.nodes.len() - 1].p) > 1e-3);
    }

    #[test]
    fn a_high_drawing_is_not_folded_over_the_centre() {
        let b = rect(0.0, 0.0, 10.0, 40.0);
        let top = max_angle(10.0, 20.0);
        assert!(top < 30.0);
        let bend = Bend::of_box(&b, 300.0).unwrap();
        assert!((bend.radius - 10.0 / top.to_radians()).abs() < 1e-9);
        assert!(bend.apply(Pt::new(10.0, 40.0)).x > bend.apply(Pt::new(0.0, 40.0)).x, "left stays left on the inner side");
    }
}

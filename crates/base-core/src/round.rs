//! Rounded corners that can be changed later. Every corner of an outline, also one where a curve ends, becomes an arc that touches both of
//! its sides. The shape remembers what it was ([`Rounded`]), so another radius starts from the sharp corners again and 0 brings them back.
//! A shape that is bent too ([`crate::bend`]) is always bent first and rounded after, so the arc keeps its radius.
use crate::bend::Bent;
use crate::bezier::{Contour, Node};
use crate::geom::{Pt, Rect, Xf};
use crate::scene::{Kind, Shape};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A turn smaller than this (radians, 8°) is no corner of its own but a step of a curve drawn with short lines.
const CORNER: f64 = 0.14;
/// How many pieces of a segment its length is measured in.
const PIECES: usize = 16;

fn add(a: Pt, b: Pt, k: f64) -> Pt {
    Pt::new(a.x + b.x * k, a.y + b.y * k)
}
fn dot(a: Pt, b: Pt) -> f64 {
    a.x * b.x + a.y * b.y
}
fn cross(a: Pt, b: Pt) -> f64 {
    a.x * b.y - a.y * b.x
}
fn unit(a: Pt) -> Option<Pt> {
    let l = a.x.hypot(a.y);
    (l > 1e-9).then(|| Pt::new(a.x / l, a.y / l))
}
fn left(a: Pt) -> Pt {
    Pt::new(-a.y, a.x)
}
fn mid(a: Pt, b: Pt, t: f64) -> Pt {
    Pt::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// A piece of an outline between two nodes.
#[derive(Clone, Copy)]
struct Seg {
    p: [Pt; 4],
    straight: bool,
    /// Its first node: which one it was, and whether that is a smooth one.
    from: usize,
    smooth: bool,
}

impl Seg {
    fn at(&self, t: f64) -> Pt {
        let [a, b, c, d] = self.p;
        if self.straight {
            return mid(a, d, t);
        }
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        Pt::new(w[0] * a.x + w[1] * b.x + w[2] * c.x + w[3] * d.x, w[0] * a.y + w[1] * b.y + w[2] * c.y + w[3] * d.y)
    }
    /// The way it goes at its start or its end.
    fn way(&self, end: bool) -> Pt {
        let [a, b, c, d] = self.p;
        let tries = if self.straight { [(a, d); 3] } else if end { [(c, d), (b, d), (a, d)] } else { [(a, b), (a, c), (a, d)] };
        tries.iter().find_map(|(p, q)| unit(Pt::new(q.x - p.x, q.y - p.y))).unwrap_or(Pt::new(1.0, 0.0))
    }
    /// The way it goes at `t`, and how much it turns there (to the left when above 0).
    fn turn(&self, t: f64) -> (Pt, f64) {
        if self.straight {
            return (self.way(false), 0.0);
        }
        // Where a handle is missing the speed is 0 at the very end.
        let t = t.clamp(1e-3, 1.0 - 1e-3);
        let [a, b, c, d] = self.p;
        let u = 1.0 - t;
        let (e, f, g) = (add(b, a, -1.0), add(c, b, -1.0), add(d, c, -1.0));
        let v = |x: f64, y: f64, z: f64| 3.0 * (u * u * x + 2.0 * u * t * y + t * t * z);
        let v = Pt::new(v(e.x, f.x, g.x), v(e.y, f.y, g.y));
        let w = Pt::new(6.0 * (u * (f.x - e.x) + t * (g.x - f.x)), 6.0 * (u * (f.y - e.y) + t * (g.y - f.y)));
        match unit(v) {
            Some(way) => (way, cross(v, w) / v.x.hypot(v.y).powi(3)),
            None => (self.way(t > 0.5), 0.0),
        }
    }
    /// The part between two places in it.
    fn part(&self, t0: f64, t1: f64) -> Seg {
        if self.straight {
            let (a, d) = (self.at(t0), self.at(t1));
            return Seg { p: [a, a, d, d], ..*self };
        }
        let cut = |p: [Pt; 4], t: f64| {
            let (a, b, c) = (mid(p[0], p[1], t), mid(p[1], p[2], t), mid(p[2], p[3], t));
            let (d, e) = (mid(a, b, t), mid(b, c, t));
            let m = mid(d, e, t);
            ([p[0], a, d, m], [m, e, c, p[3]])
        };
        let mut p = self.p;
        if t1 < 1.0 {
            p = cut(p, t1).0;
        }
        if t0 > 0.0 {
            p = cut(p, t0 / t1.max(1e-12)).1;
        }
        Seg { p, ..*self }
    }
}

/// The outline from one corner to the next.
struct Side {
    segs: Vec<Seg>,
    /// The length up to the end of each piece.
    len: Vec<f64>,
}

impl Side {
    fn new(segs: Vec<Seg>) -> Side {
        let mut len = Vec::with_capacity(segs.len() * PIECES);
        let mut sum = 0.0;
        for s in &segs {
            let mut last = s.p[0];
            for i in 1..=PIECES {
                let p = s.at(i as f64 / PIECES as f64);
                sum += p.dist(last);
                len.push(sum);
                last = p;
            }
        }
        Side { segs, len }
    }
    fn length(&self) -> f64 {
        self.len.last().copied().unwrap_or(0.0)
    }
    /// The segment and the place in it that lie `s` along the side.
    fn find(&self, s: f64) -> (usize, f64) {
        let s = s.clamp(0.0, self.length());
        let i = self.len.partition_point(|l| *l < s).min(self.len.len() - 1);
        let from = if i == 0 { 0.0 } else { self.len[i - 1] };
        let t = (s - from) / (self.len[i] - from).max(1e-15);
        (i / PIECES, ((i % PIECES) as f64 + t.clamp(0.0, 1.0)) / PIECES as f64)
    }
    /// `s` away from its start, or (`back`) from its end: the point, the way on from there, and how much it turns that way.
    fn probe(&self, s: f64, back: bool) -> (Pt, Pt, f64) {
        let (i, t) = self.find(if back { self.length() - s } else { s });
        let (way, k) = self.segs[i].turn(t);
        let p = self.segs[i].at(t);
        if back { (p, Pt::new(-way.x, -way.y), -k) } else { (p, way, k) }
    }
    /// The length of the straight piece at its start or (`back`) its end; 0 when that one is a curve.
    fn straight(&self, back: bool) -> f64 {
        let s = if back { self.segs.last() } else { self.segs.first() };
        s.filter(|s| s.straight).map_or(0.0, |s| s.p[0].dist(s.p[3]))
    }
}

/// The arc in place of a corner: how much it takes of the side before it and of the one after it, and its circle.
#[derive(Clone, Copy)]
struct Arc {
    before: f64,
    after: f64,
    centre: Pt,
    r: f64,
}

/// The arc of the radius `r` that touches the end of `a` and the start of `b` and takes at most `max` of each. The largest that fits when
/// `r` does not; `None` where there is nothing to round.
fn arc_at(a: &Side, b: &Side, r: f64, max: (f64, f64)) -> Option<Arc> {
    let way = a.segs.last()?.way(true);
    let (mut u, mut v) = (Pt::new(-way.x, -way.y), b.segs.first()?.way(false));
    let p = b.segs.first()?.p[0];
    let most = max.0.min(max.1);
    let angle = |u: Pt, v: Pt| dot(u, v).clamp(-1.0, 1.0).acos();
    let mut theta = angle(u, v);
    // How far from the corner the first arc is looked for.
    let mut near = 0.05 * most;
    if theta < 0.15 {
        // The sides leave the corner next to each other (the dip of a heart): how they lie is seen a little further on.
        for i in 1..=20 {
            near = most * i as f64 / 20.0;
            let to = |q: Pt| unit(add(q, p, -1.0));
            let (Some(x), Some(y)) = (to(a.probe(near, true).0), to(b.probe(near, false).0)) else { continue };
            (u, v, theta) = (x, y, angle(x, y));
            if theta >= 0.15 {
                break;
            }
        }
    }
    if !(1e-3..=std::f64::consts::PI - 1e-3).contains(&theta) || r <= 0.0 || most < 1e-9 {
        return None;
    }
    let tan = (theta / 2.0).tan();
    // Between two straight lines it is known at once.
    let lines = a.straight(true).min(b.straight(false));
    let whole = a.segs.len() == 1 && b.segs.len() == 1 && lines > 0.0;
    let d = if whole { (r / tan).min(most) } else { r / tan };
    if d <= lines.min(most) * (1.0 + 1e-12) {
        let r = d * tan;
        let inner = unit(add(u, v, 1.0))?;
        return Some(Arc { before: d, after: d, centre: add(p, inner, r / (theta / 2.0).sin()), r });
    }
    // Which side of `a` the inside of the corner is on.
    let side = cross(u, v).signum();
    let solve = |r: f64, start: (f64, f64)| -> Option<Arc> {
        let (mut s, mut t) = start;
        let step = most * 0.3;
        for _ in 0..40 {
            let ((pa, ta, ka), (pb, tb, kb)) = (a.probe(s, true), b.probe(t, false));
            let (ca, cb) = (add(pa, left(ta), side * r), add(pb, left(tb), -side * r));
            let f = add(ca, cb, -1.0);
            let (ea, eb) = (1.0 - r * side * ka, 1.0 + r * side * kb);
            if f.x.hypot(f.y) < 1e-8 {
                let fits = s > 0.0 && t > 0.0 && s <= max.0 * (1.0 + 1e-9) && t <= max.1 * (1.0 + 1e-9);
                return (fits && ea > 0.0 && eb > 0.0).then_some(Arc { before: s, after: t, centre: mid(ca, cb, 0.5), r });
            }
            let (ja, jb) = (Pt::new(ta.x * ea, ta.y * ea), Pt::new(-tb.x * eb, -tb.y * eb));
            let det = cross(ja, jb);
            if det.abs() < 1e-12 {
                return None;
            }
            s += (-cross(f, jb) / det).clamp(-step, step);
            t += (-cross(ja, f) / det).clamp(-step, step);
            if !s.is_finite() || !t.is_finite() || s < -most || t < -most || s > 2.0 * max.0 || t > 2.0 * max.1 {
                return None;
            }
        }
        None
    };
    // From a small one, which is next to the corner, up to the one wanted, each found from the one before it.
    let want = r.min(20.0 * most * tan.max(1.0));
    let first = near * tan;
    let mut best: Option<Arc> = None;
    let guess = |best: &Option<Arc>, r: f64| best.as_ref().map_or((r / tan, r / tan), |b| (b.before * r / b.r, b.after * r / b.r));
    // Down to one smaller than the first.
    let mut now = first;
    while now > want {
        best = solve(now, guess(&best, now)).or(best);
        now = (now / 1.35).max(want);
        if now == want {
            break;
        }
    }
    if let Some(x) = solve(now, guess(&best, now)).filter(|_| now == want) {
        return Some(x);
    }
    best = best.filter(|b| b.r <= want);
    let mut fail = None;
    let mut missed = 0;
    loop {
        match solve(now, guess(&best, now)) {
            Some(x) => {
                best = Some(x);
                (fail, missed) = (None, 0);
            }
            None => {
                fail = fail.or(Some(now));
                missed += 1;
            }
        }
        if now >= want || missed > 3 {
            break;
        }
        now = (now * 1.35).min(want);
    }
    // The largest one that fits.
    if let (Some(high), Some(b)) = (fail, best) {
        let (mut lo, mut hi) = (b.r, high);
        for _ in 0..24 {
            if hi - lo < 1e-6 * hi {
                break;
            }
            let r = (lo + hi) / 2.0;
            match solve(r, guess(&best, r)) {
                Some(x) => (best, lo) = (Some(x), r),
                None => hi = r,
            }
        }
    }
    best
}

/// The curves of an arc from `from` to `to`, a quarter turn each at most.
fn arc_segs(arc: &Arc, from: Pt, to: Pt) -> Vec<Seg> {
    let (c, r) = (arc.centre, arc.r);
    let a = (from.y - c.y).atan2(from.x - c.x);
    let mut sweep = (to.y - c.y).atan2(to.x - c.x) - a;
    if sweep > std::f64::consts::PI {
        sweep -= std::f64::consts::TAU;
    } else if sweep < -std::f64::consts::PI {
        sweep += std::f64::consts::TAU;
    }
    let n = (sweep.abs() / std::f64::consts::FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
    let step = sweep / n as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan() * r;
    let at = |i: usize| {
        let (sin, cos) = (a + step * i as f64).sin_cos();
        (if i == 0 { from } else if i == n { to } else { Pt::new(c.x + r * cos, c.y + r * sin) }, Pt::new(-sin * k, cos * k))
    };
    (0..n).map(|i| {
        let ((p, v), (q, w)) = (at(i), at(i + 1));
        Seg { p: [p, add(p, v, 1.0), add(q, w, -1.0), q], straight: false, from: usize::MAX, smooth: i > 0 }
    }).collect()
}

/// The segments of an outline without those of no length.
fn segs_of(c: &Contour) -> Vec<Seg> {
    (0..c.seg_count()).filter_map(|i| {
        let p = c.seg(i);
        let straight = !c.seg_is_curve(i);
        p[1..].iter().any(|q| q.dist(p[0]) > 1e-7).then_some(Seg { p, straight, from: i, smooth: c.nodes[i].smooth })
    }).collect()
}

/// The turn (radians, 0 to π) of the outline between two segments.
fn bend_between(a: &Seg, b: &Seg) -> f64 {
    dot(a.way(true), b.way(false)).clamp(-1.0, 1.0).acos()
}

/// Is there a corner between two segments?
fn is_corner(a: &Seg, b: &Seg) -> bool {
    !b.smooth && bend_between(a, b) > CORNER
}

/// Round the corners of `c`, of straight lines and of curves. `only` limits it to those nodes. Next to another corner an arc takes at most
/// half of the side between them. Returns how many corners changed.
pub fn round_contour(c: &Contour, radius: f64, only: Option<&HashSet<usize>>) -> (Contour, usize) {
    let segs = segs_of(c);
    let n = segs.len();
    if n < 2 || !radius.is_finite() || radius <= 0.0 {
        return (c.clone(), 0);
    }
    // The segments that start at a corner. A chosen node is one however little it turns.
    let starts: Vec<usize> = (0..n).filter(|&i| {
        let (a, b) = (&segs[(i + n - 1) % n], &segs[i]);
        let inner = c.closed || i > 0;
        inner && (is_corner(a, b) || (only.is_some_and(|o| o.contains(&b.from)) && !b.smooth && bend_between(a, b) > 1e-3))
    }).collect();
    if starts.is_empty() {
        return (c.clone(), 0);
    }
    let mut cuts = starts.clone();
    if !c.closed {
        cuts.insert(0, 0);
    }
    let sides: Vec<Side> = cuts.iter().enumerate().map(|(k, &from)| {
        let to = cuts.get(k + 1).copied().unwrap_or(if c.closed { cuts[0] + n } else { n });
        Side::new((from..to).map(|i| segs[i % n]).collect())
    }).collect();
    let m = sides.len();
    // `arcs[k]` is the arc before the side `k`. An open end leaves the whole side to the corner at its other end.
    let share = |k: usize| sides[k].length() / if !c.closed && (k == 0 || k == m - 1) { 1.0 } else { 2.0 };
    let arcs: Vec<Option<Arc>> = (0..m).map(|k| {
        if !c.closed && k == 0 || only.is_some_and(|o| !o.contains(&segs[cuts[k]].from)) {
            return None;
        }
        let before = (k + m - 1) % m;
        arc_at(&sides[before], &sides[k], radius, (share(before), share(k)))
    }).collect();
    let changed = arcs.iter().flatten().count();
    if changed == 0 {
        return (c.clone(), 0);
    }
    let mut out: Vec<Seg> = Vec::with_capacity(n + 2 * changed);
    for (k, side) in sides.iter().enumerate() {
        let next = if k + 1 < m { arcs[k + 1] } else if c.closed { arcs[0] } else { None };
        let (from, to) = (arcs[k].map_or(0.0, |a| a.after), side.length() - next.map_or(0.0, |a| a.before));
        let mut first = arcs[k].is_some();
        // Two arcs that meet leave nothing of the side.
        if to - from > 1e-7 {
            let ((i0, t0), (i1, t1)) = (if from > 0.0 { side.find(from) } else { (0, 0.0) }, if next.is_some() { side.find(to) } else { (side.segs.len() - 1, 1.0) });
            for i in i0..=i1 {
                let part = side.segs[i].part(if i == i0 { t0 } else { 0.0 }, if i == i1 { t1 } else { 1.0 });
                if part.p[0].dist(part.p[3]) > 1e-9 || !part.straight {
                    out.push(Seg { smooth: if first { !part.straight } else { part.smooth }, ..part });
                    first = false;
                }
            }
        }
        if let Some(arc) = next {
            let start = side.probe(arc.before, true).0;
            let end = sides[(k + 1) % m].probe(arc.after, false).0;
            let mut made = arc_segs(&arc, start, end);
            // It goes on smoothly from a curve and from another arc.
            made[0].smooth = out.last().is_some_and(|s| !s.straight) || (to - from <= 1e-7 && arcs[k].is_some());
            out.extend(made);
        }
    }
    let mut nodes: Vec<Node> = out.iter().map(|s| Node { p: s.p[0], hin: s.p[0], hout: if s.straight { s.p[0] } else { s.p[1] }, smooth: s.smooth }).collect();
    if !c.closed {
        let p = out[out.len() - 1].p[3];
        nodes.push(Node { smooth: c.nodes[c.nodes.len() - 1].smooth, ..Node::corner(p) });
    }
    let count = nodes.len();
    for (i, s) in out.iter().enumerate().filter(|(_, s)| !s.straight) {
        nodes[(i + 1) % count].hin = s.p[2];
    }
    (Contour { nodes, closed: c.closed }, changed)
}

/// What a shape was before its corners were rounded, kept with it. The shape itself is the rounded one, so everything that reads a drawing
/// needs to know nothing of this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rounded {
    /// The radius as the shape was then.
    pub radius: f64,
    pub kind: Kind,
    pub xf: Xf,
    /// The arc it had (see [`crate::bend`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bent: Option<Box<Bent>>,
    /// What was done to the outlines since (the `xf` of the shape comes after that).
    pub after: Xf,
    /// A sum over the rounded outlines: another one now means that they were changed by hand.
    mark: f64,
}

impl Shape {
    /// What the shape was before its corners were rounded; `None` when they are not, or when it was changed by hand since.
    pub fn rounded_from(&self) -> Option<&Rounded> {
        self.rounded.as_deref().filter(|r| crate::bend::same_mark(r.mark, &self.kind))
    }

    /// Put the transform into the outlines, as [`Shape::to_bezier`] does, and keep the radius.
    pub(crate) fn rounded_moved(&self, kind: &Kind) -> Option<Box<Rounded>> {
        self.rounded_from().map(|r| Box::new(Rounded { after: r.after.then(self.xf), mark: crate::bend::mark(kind), ..r.clone() }))
    }

    /// The radius of its rounded corners as it is now, scaled with the shape; 0 when they are sharp.
    pub fn corner_radius(&self) -> f64 {
        self.rounded_from().map_or(0.0, |r| r.radius * r.after.then(self.xf).det().abs().sqrt())
    }

    /// The shape with its sharp corners; `None` when they are not rounded.
    pub fn sharp(&self) -> Option<Shape> {
        self.rounded_from().map(|r| Shape { kind: r.kind.clone(), xf: r.xf.then(r.after).then(self.xf), bent: r.bent.clone(), rounded: None, ..self.clone() })
    }
}

/// Can the corners of the shape be rounded (it is no picture, no nesting area)?
pub fn can_round(s: &Shape) -> bool {
    !s.is_image() && !s.nest_area
}

/// The shape with corners of `radius` instead of the ones it has (0: sharp again), and how many were rounded.
pub fn round_shape(s: &Shape, radius: f64) -> (Shape, usize) {
    let sharp = s.sharp().unwrap_or_else(|| Shape { rounded: None, ..s.clone() });
    if radius <= 0.0 || !can_round(s) {
        return (sharp, 0);
    }
    use rayon::prelude::*;
    let made: Vec<(Contour, usize)> = sharp.local_contours().par_iter().map(|c| round_contour(&c.transformed(&sharp.xf), radius, None)).collect();
    let n = made.iter().map(|(_, n)| n).sum();
    if n == 0 {
        return (sharp, 0);
    }
    let kind = Kind::Bezier(made.into_iter().map(|(c, _)| c).collect());
    let rounded = Rounded { radius, bent: sharp.bent_from().map(|b| Box::new(b.clone())), kind: sharp.kind.clone(), xf: sharp.xf, after: Xf::IDENTITY, mark: crate::bend::mark(&kind) };
    (Shape { kind, xf: Xf::IDENTITY, bent: None, rounded: Some(Box::new(rounded)), ..sharp }, n)
}

/// The largest radius worth choosing for these shapes: half of the shorter side of the largest one.
pub fn most(parts: &[&Shape]) -> f64 {
    let half = |b: Rect| b.width().min(b.height()) / 2.0;
    parts.iter().filter_map(|s| s.sharp().map_or_else(|| s.bounds(), |s| s.bounds())).map(half).fold(0.0, f64::max)
}

/// The corner a radius is chosen at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    pub p: Pt,
    /// The way into the shape, between the two sides.
    pub inner: Pt,
    /// How far the centre of the arc goes that way for each millimetre of its radius (for a very sharp corner less than it truly does).
    pub reach: f64,
}

/// The corner of the shape (as it is without rounding) nearest to its top left that points outwards.
pub fn corner_of(s: &Shape) -> Option<Corner> {
    let sharp = s.sharp();
    let s = sharp.as_ref().unwrap_or(s);
    if !can_round(s) {
        return None;
    }
    let area = |segs: &[Seg]| segs.iter().map(|s| cross(s.p[0], s.p[3])).sum::<f64>();
    s.local_contours().iter().map(|c| c.transformed(&s.xf)).filter_map(|c| {
        let segs = segs_of(&c);
        let (n, turn) = (segs.len(), if c.closed { area(&segs) } else { 0.0 });
        (if c.closed { 0 } else { 1 }..n).filter_map(|i| {
            let (a, b) = (&segs[(i + n - 1) % n], &segs[i]);
            let (u, v) = (a.way(true), b.way(false));
            if !is_corner(a, b) || cross(u, v) * turn < 0.0 {
                return None;
            }
            let half = (std::f64::consts::PI - bend_between(a, b)) / 2.0;
            Some(Corner { p: b.p[0], inner: unit(add(v, u, -1.0))?, reach: 1.0 / half.sin().max(0.25) })
        }).min_by(|a, b| (a.p.x + a.p.y).total_cmp(&(b.p.x + b.p.y))).map(|k| (turn.abs(), k))
    }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, k)| k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bend::{bend_shapes, frame_of, Arcs};

    fn shape(kind: Kind, xf: Xf) -> Shape {
        let mut s = crate::scene::Scene::default();
        s.add(0, kind, xf);
        s.shapes.remove(0)
    }

    /// The sharpest turn (degrees) at any node.
    fn sharpest(c: &Contour) -> f64 {
        let s = segs_of(c);
        let n = s.len();
        (if c.closed { 0 } else { 1 }..n).map(|i| bend_between(&s[(i + n - 1) % n], &s[i]).to_degrees()).fold(0.0, f64::max)
    }

    #[test]
    fn a_corner_between_curves_becomes_an_arc_that_touches_both() {
        // A half circle on its chord, a lens of two arcs, and the heart (one corner in, one out).
        let k = 0.5522847498 * 20.0;
        let n = |x: f64, y: f64, i: (f64, f64), o: (f64, f64), smooth: bool| Node { p: Pt::new(x, y), hin: Pt::new(x + i.0, y + i.1), hout: Pt::new(x + o.0, y + o.1), smooth };
        let half = Contour { nodes: vec![n(0.0, 20.0, (0.0, 0.0), (0.0, -k), false), n(20.0, 0.0, (-k, 0.0), (k, 0.0), true), n(40.0, 20.0, (0.0, -k), (0.0, 0.0), false)], closed: true };
        let lens = Contour { nodes: vec![n(0.0, 0.0, (10.0, 10.0), (10.0, -10.0), false), n(40.0, 0.0, (-10.0, -10.0), (-10.0, 10.0), false)], closed: true };
        for (c, corners) in [(half, 2), (lens, 2), (Contour::heart(40.0, 40.0), 2)] {
            for r in [0.2, 1.0, 2.0] {
                let (out, n) = round_contour(&c, r, None);
                assert_eq!(n, corners);
                assert!(sharpest(&out) < 0.5, "r {r}: {}", sharpest(&out));
                // What was added lies on circles of this radius: the sharpest curve is theirs.
                let poly = out.flatten(0.0005);
                let old = c.flatten(0.0005);
                assert!(poly.pts.iter().all(|p| old.dist_to(*p) < 2.5 * r) && poly.pts.len() > 20);
                assert!(poly.area().abs() < old.area().abs() + 10.0 * r);
                let tight = segs_of(&out).iter().flat_map(|s| [0.3, 0.5, 0.7].map(|t| s.turn(t).1.abs())).fold(0.0, f64::max);
                assert!((tight - 1.0 / r).abs() < 0.02 / r, "r {r}: {tight}");
            }
            // One that is too large becomes the largest that fits.
            let (out, n) = round_contour(&c, 500.0, None);
            assert!(n == corners && sharpest(&out) < 0.5, "{n} {}", sharpest(&out));
        }
    }

    #[test]
    fn nodes_on_a_side_and_curves_of_short_lines_are_no_corners() {
        // A square with a node in the middle of each side: the arc may reach past it.
        let mut c = Contour::rect(10.0, 10.0);
        for i in (0..4).rev() {
            c.insert_node(i, 0.8);
        }
        let (out, n) = round_contour(&c, 4.0, None);
        let (plain, _) = round_contour(&Contour::rect(10.0, 10.0), 4.0, None);
        assert_eq!(n, 4);
        assert!((out.flatten(0.001).area().abs() - plain.flatten(0.001).area().abs()).abs() < 1e-3);
        assert_eq!(round_contour(&Contour::polygon(72, 10.0, 10.0), 1.0, None).1, 0);
        // A chosen node is rounded however little it turns.
        assert_eq!(round_contour(&Contour::polygon(72, 10.0, 10.0), 1.0, Some(&[3usize].into_iter().collect())).1, 1);
        // Doubled nodes do no harm, an open line keeps its ends.
        let line = Contour { nodes: [(0.0, 0.0), (10.0, 0.0), (10.0, 0.0), (10.0, 8.0)].iter().map(|p| Node::corner(Pt::new(p.0, p.1))).collect(), closed: false };
        let (out, n) = round_contour(&line, 6.0, None);
        assert_eq!(n, 1);
        assert!(!out.closed && out.nodes[0].p == Pt::new(0.0, 0.0) && out.nodes.last().unwrap().p == Pt::new(10.0, 8.0));
        assert!(out.nodes.iter().any(|n| n.p.dist(Pt::new(4.0, 0.0)) < 1e-9), "6 of 8: an open end leaves its whole side");
    }

    #[test]
    fn every_letter_can_be_rounded() {
        let t = crate::text::TextData { text: "Wesołych Świąt & 2026 ®".into(), ..Default::default() };
        let s = shape(Kind::Text(t), Xf::rotate(0.3).then(Xf::translate(50.0, 20.0)));
        for r in [0.1, 0.5, 30.0] {
            let (out, n) = round_shape(&s, r);
            assert!(n > 60, "{n}");
            let (a, b) = (s.bounds().unwrap(), out.bounds().unwrap());
            assert!(b.min.x > a.min.x - 0.05 && b.max.x < a.max.x + 0.05 && b.min.y > a.min.y - 0.05 && b.max.y < a.max.y + 0.05);
            assert!(out.local_contours().iter().all(|c| c.nodes.iter().all(|n| n.p.x.is_finite() && n.hin.x.is_finite() && n.hout.y.is_finite())));
            assert!(round_shape(&out, 0.0).0.kind == s.kind, "a text again");
        }
    }

    #[test]
    fn the_radius_is_changed_from_the_sharp_shape_and_taken_away() {
        let r = shape(Kind::Rect { w: 40.0, h: 20.0 }, Xf::translate(5.0, 5.0));
        let (first, n) = round_shape(&r, 3.0);
        assert!(n == 4 && first.corner_radius() == 3.0 && first.bounds().unwrap().width() == 40.0);
        // Moved, made twice as big, saved and read, and its transform put into the outlines.
        let xf = Xf::scale(2.0, 2.0).then(Xf::rotate(0.5)).then(Xf::translate(3.0, 1.0));
        let mut now = Shape { xf: first.xf.then(xf), ..first };
        now = serde_json::from_str(&serde_json::to_string(&now).unwrap()).unwrap();
        now.to_bezier();
        assert!((now.corner_radius() - 6.0).abs() < 1e-9);
        let (other, _) = round_shape(&now, 1.0);
        let direct = round_shape(&Shape { xf: r.xf.then(xf), ..r.clone() }, 1.0).0;
        let (Kind::Bezier(a), Kind::Bezier(b)) = (&other.kind, &direct.kind) else { panic!() };
        assert!(a[0].nodes.iter().zip(&b[0].nodes).all(|(p, q)| p.p.dist(q.p) < 1e-9) && a[0].nodes.len() == 8);
        let back = round_shape(&other, 0.0).0;
        assert!(back.kind == r.kind && back.rounded.is_none());
        // Changed by hand: it is rounded from what it is now.
        let mut hand = other.clone();
        if let Kind::Bezier(cs) = &mut hand.kind {
            cs[0].nodes[0].p.x += 0.01;
        }
        assert!(hand.corner_radius() == 0.0 && hand.sharp().is_none());
        // Nothing to round.
        let e = shape(Kind::Ellipse { w: 10.0, h: 5.0 }, Xf::IDENTITY);
        assert_eq!(round_shape(&e, 1.0), (e, 0));
        assert!(!serde_json::to_string(&r).unwrap().contains("rounded"));
    }

    /// The arc and the rounding do not get in each other's way: whichever was first, both can be changed and taken away.
    #[test]
    fn a_shape_is_bent_and_rounded_in_any_order() {
        let r = shape(Kind::Rect { w: 60.0, h: 20.0 }, Xf::translate(5.0, 5.0));
        let bend = |s: &Shape, up: f64| bend_shapes(&[s], Arcs { up, side: 0.0 }, false).remove(0);
        let round = |s: &Shape, r: f64| round_shape(s, r).0;
        let (a, b) = (round(&bend(&r, 80.0), 3.0), bend(&round(&r, 3.0), 80.0));
        let same = |a: &Shape, b: &Shape| {
            let (p, q) = (a.polys(), b.polys());
            p.len() == q.len() && p[0].pts.iter().all(|x| q[0].dist_to(*x) < 0.05) && q[0].pts.iter().all(|x| p[0].dist_to(*x) < 0.05)
        };
        assert!(same(&a, &b) && (a.corner_radius(), b.corner_radius()) == (3.0, 3.0));
        assert_eq!(a.rounded_from().and_then(|r| r.bent.as_ref()).map(|b| b.angle), Some(80.0));
        for s in [&a, &b] {
            assert_eq!(frame_of(&[s]).unwrap().arcs.up, 80.0);
            assert!(same(&bend(s, 30.0), &round(&bend(&r, 30.0), 3.0)));
            assert!(same(&bend(s, 0.0), &round(&r, 3.0)));
            assert!(same(&round(s, 0.0), &bend(&r, 80.0)));
            assert!(round(&bend(s, 0.0), 0.0).kind == r.kind && bend(&round(s, 0.0), 0.0).kind == r.kind);
        }
        // A text by itself stays a text under it.
        let t = shape(Kind::Text(Default::default()), Xf::IDENTITY);
        let t = bend(&round(&t, 0.3), 40.0);
        assert!(matches!(&t.sharp().unwrap().kind, Kind::Text(d) if d.bend == 40.0));
    }

    #[test]
    fn the_corner_of_the_handle_is_at_the_top_left() {
        let r = shape(Kind::Rect { w: 40.0, h: 20.0 }, Xf::translate(5.0, 5.0));
        for s in [r.clone(), round_shape(&r, 4.0).0] {
            let c = corner_of(&s).unwrap();
            assert!(c.p.dist(Pt::new(5.0, 5.0)) < 1e-9 && c.inner.dist(Pt::new(0.5f64.sqrt(), 0.5f64.sqrt())) < 1e-9 && (c.reach - 2f64.sqrt()).abs() < 1e-9);
            assert_eq!(most(&[&s]), 10.0);
        }
        // Mirrored it still points into the shape; a circle has none.
        let c = corner_of(&Shape { xf: Xf::scale(-1.0, 1.0), ..r }).unwrap();
        assert!(c.p.dist(Pt::new(-40.0, 0.0)) < 1e-9 && c.inner.x > 0.0 && c.inner.y > 0.0);
        assert!(corner_of(&shape(Kind::Ellipse { w: 4.0, h: 4.0 }, Xf::IDENTITY)).is_none());
    }
}

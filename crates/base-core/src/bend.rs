//! Bending outlines into an arc: the line across the middle of the drawing becomes a part of a circle and keeps its length, what is
//! above and below it fans out and in. A text bent like that reads along the arc, with joined letters still joined.
use crate::bezier::{Contour, Node};
use crate::geom::{Pt, Rect, Xf};
use crate::image::ImageData;
use crate::scene::{Kind, Shape};
use serde::{Deserialize, Serialize};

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

    /// The point that [`Bend::apply`] puts at `q`; on the far side of the circle the one nearer to the middle.
    pub fn invert(&self, q: Pt) -> Pt {
        let (x, y) = (q.x - self.mid.x, self.mid.y + self.radius - q.y);
        let side = self.radius.signum();
        Pt::new(self.mid.x + self.radius * (x * side).atan2(y * side), self.mid.y + self.radius - x.hypot(y) * side)
    }

    /// How much what lies at `p` is turned (radians): the way the arc runs there.
    pub fn turn_at(&self, p: Pt) -> f64 {
        (p.x - self.mid.x) / self.radius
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

/// The turn from the frame of an arc that runs left–right into the drawing (`side`; none for one that runs up–down): the `x` of the frame
/// runs up the drawing and its way up is to the left, so the arch bulges to the left and the handle of the arc is at the right. Written
/// out, so that nothing straight gets a crooked last digit.
pub fn side_turn(side: bool) -> Xf {
    if side { Xf { a: 0.0, b: -1.0, c: 1.0, d: 0.0, e: 0.0, f: 0.0 } } else { Xf::IDENTITY }
}

/// The other way: from the drawing into the frame of an arc that runs left–right.
pub fn into_side(side: bool) -> Xf {
    if side { Xf { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 0.0, f: 0.0 } } else { Xf::IDENTITY }
}

fn is_false(v: &bool) -> bool {
    !*v
}

/// The box of outlines (their curves taken closely); `None` for none.
pub fn box_of(cs: &[Contour]) -> Option<Rect> {
    cs.iter().filter_map(|c| c.flatten(0.02).bounds()).reduce(Rect::union)
}

/// What a bent shape was before, kept with it: its arc can be changed or taken away later, as often as one likes, and nothing is bent
/// twice. The shape itself is the bent one, so everything that reads a drawing needs to know nothing of this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bent {
    pub angle: f64,
    /// The box of all that was bent together, before it was bent.
    pub frame: Rect,
    /// The shape before it was bent, as it lay then.
    pub kind: Kind,
    pub xf: Xf,
    /// What was done to the outlines of the shape since they were bent (its `xf` comes after that).
    pub after: Xf,
    /// A sum over the bent outlines: another one now means that they were changed by hand, and this is of no use any more.
    mark: f64,
    /// The arc runs left–right: `frame` is in the turned frame ([`side_turn`]). Not written for one that runs up–down.
    #[serde(default, skip_serializing_if = "is_false")]
    pub side: bool,
}

/// See [`Bent::mark`]. A float can come back from a file with another last digit, so two marks are never compared exactly.
fn mark(k: &Kind) -> f64 {
    match k {
        Kind::Bezier(cs) => {
            let mut sum = 0.0;
            for (i, n) in cs.iter().flat_map(|c| &c.nodes).enumerate() {
                let one = n.p.x + 1.7 * n.p.y + 0.31 * n.hin.x + 0.53 * n.hin.y + 0.71 * n.hout.x + 0.97 * n.hout.y;
                sum += one * (1.0 + (i % 13) as f64 * 0.1) + 1.0;
            }
            sum + cs.len() as f64
        }
        Kind::Image(m) => {
            // Every pixel counts, and this is asked in every frame: eight at a time, the parts side by side.
            use rayon::prelude::*;
            let part = |p: &[u8]| {
                let words = p.chunks_exact(8);
                let rest = words.remainder().iter().fold(7u64, |h, g| h.wrapping_mul(31).wrapping_add(*g as u64));
                words.filter_map(|w| w.try_into().ok()).fold(rest, |h, w| (h ^ u64::from_le_bytes(w)).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23))
            };
            let parts: Vec<u64> = m.gray.par_chunks(1 << 18).map(part).collect();
            let px = (parts.iter().fold(0u64, |h, p| (h ^ p).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23)) >> 32) as u32;
            px as f64 + m.w * 1.3 + m.h * 1.7 + m.px_w as f64 + m.invert as u8 as f64 * 0.5
        }
        _ => f64::NAN,
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

impl Shape {
    /// What the shape was before it was bent; `None` when it is not bent, or was changed by hand since.
    pub fn bent_from(&self) -> Option<&Bent> {
        self.bent.as_deref().filter(|b| {
            let now = mark(&self.kind);
            (b.mark - now).abs() <= 1e-12 * (1.0 + now.abs())
        })
    }

    /// Put the transform into the outlines, as [`Shape::to_bezier`] does, and keep the arc.
    pub(crate) fn bent_moved(&self, kind: &Kind) -> Option<Box<Bent>> {
        self.bent_from().map(|b| Box::new(Bent { after: b.after.then(self.xf), mark: mark(kind), ..b.clone() }))
    }
}

/// What the arc of some shapes is measured on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The box before it is bent, and the height of the line in it that keeps its length.
    pub b: Rect,
    pub line: f64,
    /// Where the bent box goes in the drawing.
    pub xf: Xf,
    /// The arc now (degrees): above 0 an arch, below 0 a smile.
    pub angle: f64,
    /// The arc runs left–right ([`side_turn`] is the start of `xf`).
    pub side: bool,
}

impl Frame {
    /// That of shapes without an arc, which have the box `b`.
    pub fn straight(b: Rect) -> Frame {
        Frame { b, line: (b.min.y + b.max.y) / 2.0, xf: Xf::IDENTITY, angle: 0.0, side: false }
    }

    /// That of shapes without an arc, which have the box `b`, for an arc up–down or (`side`) left–right.
    pub fn straight_way(b: Rect, side: bool) -> Frame {
        if !side {
            return Frame::straight(b);
        }
        // The box turned into the frame: its corners, the way `into_side` takes them.
        let b = Rect { min: Pt::new(-b.max.y, b.min.x), max: Pt::new(-b.min.y, b.max.x) };
        Frame { b, line: (b.min.y + b.max.y) / 2.0, xf: side_turn(true), angle: 0.0, side: true }
    }

    /// How long the line is that becomes the arc, in the drawing.
    pub fn length(&self) -> f64 {
        self.b.width() * self.xf.a.hypot(self.xf.b)
    }

    /// The largest angle each way: with the ends down, and with the ends up.
    pub fn limits(&self) -> (f64, f64) {
        (max_angle(self.b.width(), self.b.max.y - self.line), max_angle(self.b.width(), self.line - self.b.min.y))
    }

    /// The line that keeps its length, bent by `angle`, as it lies in the drawing.
    pub fn arc(&self, angle: f64) -> Vec<Pt> {
        let bend = Bend::new(&self.b, self.line, angle);
        (0..=48)
            .map(|i| Pt::new(self.b.min.x + self.b.width() * i as f64 / 48.0, self.line))
            .map(|p| self.xf.apply(bend.map_or(p, |b| b.apply(p))))
            .collect()
    }

    /// The way up of what is bent, in the drawing: an arch goes there with its middle.
    pub fn up(&self) -> Pt {
        let (x, y) = (-self.xf.c, -self.xf.d);
        let l = x.hypot(y).max(1e-12);
        Pt::new(x / l, y / l)
    }
}

/// A text by itself stays a text: the arc is one of its own settings.
fn lone_text<'a>(parts: &[&'a Shape]) -> Option<&'a Shape> {
    match parts {
        [s] if matches!(s.kind, Kind::Text(_)) => Some(s),
        _ => None,
    }
}

/// The arc all of `parts` were bent into together; `None` when they were not.
fn common<'a>(parts: &[&'a Shape]) -> Option<&'a Bent> {
    let first = parts.first()?.bent_from()?;
    let same = |b: &Bent| b.side == first.side && near(b.angle, first.angle) && [(b.frame.min, first.frame.min), (b.frame.max, first.frame.max)].iter().all(|(p, q)| near(p.x, q.x) && near(p.y, q.y));
    parts[1..].iter().all(|s| s.bent_from().is_some_and(same)).then_some(first)
}

/// The outlines of a shape as they lie in the drawing.
fn outlines(kind: &Kind, xf: &Xf) -> Vec<Contour> {
    crate::scene::contours_of(kind).iter().map(|c| c.transformed(xf)).collect()
}

/// What the arc of `parts` is measured on when they have one already (or are one text); quick, unlike [`frame_of`].
pub fn known_frame(parts: &[&Shape]) -> Option<Frame> {
    let f = if let Some(s) = lone_text(parts) {
        let Kind::Text(t) = &s.kind else { return None };
        return text_frame(s, t, t.bend_side);
    } else {
        let b = common(parts)?;
        Frame { b: b.frame, line: (b.frame.min.y + b.frame.max.y) / 2.0, xf: side_turn(b.side).then(b.after.then(parts[0].xf)), angle: b.angle, side: b.side }
    };
    (f.b.width() > 1e-6).then_some(f)
}

/// The frame of the arc of the text `t` (the shape `s`) running up–down or (`side`) left–right; its angle is that of the text when its
/// arc runs that way, else 0.
fn text_frame(s: &Shape, t: &crate::text::TextData, side: bool) -> Option<Frame> {
    let (b, line) = crate::text::straight_box_way(t, side)?;
    let angle = if t.bend_side == side { t.bend } else { 0.0 };
    (b.width() > 1e-6).then_some(Frame { b, line, xf: side_turn(side).then(s.xf), angle, side })
}

/// What the arc of `parts` running up–down or (`side`) left–right is measured on; `None` when there is nothing to bend. Shapes have one
/// arc: those bent the other way are measured as they were before it.
pub fn frame_of(parts: &[&Shape], side: bool) -> Option<Frame> {
    if let Some(s) = lone_text(parts) {
        let Kind::Text(t) = &s.kind else { return None };
        return text_frame(s, t, side);
    }
    let into = into_side(side);
    if let Some(c) = common(parts) {
        if c.side == side {
            return known_frame(parts);
        }
        let b = parts.iter().filter_map(|s| s.bent_from()).filter_map(|b| box_of(&outlines(&b.kind, &b.xf.then(into)))).reduce(Rect::union)?;
        let since = c.after.then(parts[0].xf);
        return (b.width() > 1e-6).then(|| Frame { b, line: (b.min.y + b.max.y) / 2.0, xf: side_turn(side).then(since), angle: 0.0, side });
    }
    let b = parts.iter().filter_map(|s| box_of(&outlines(&s.kind, &s.xf.then(into)))).reduce(Rect::union)?;
    (b.width() > 1e-6).then(|| Frame { b, line: (b.min.y + b.max.y) / 2.0, xf: side_turn(side), angle: 0.0, side })
}

/// The most pixels of a bent picture.
const MAX_PX: f64 = 16.0e6;

/// A picture bent, and where its corner goes. What lies beside the bent picture is nothing: white, or black in a negative.
fn picture(m: &ImageData, xf: &Xf, bend: &Bend) -> Option<(ImageData, Pt)> {
    let back = xf.inverse()?;
    let b = box_of(&outlines(&Kind::Rect { w: m.w, h: m.h }, xf).iter().map(|c| bend.contour(c)).collect::<Vec<_>>())?;
    let (w, h) = (b.width().max(1e-6), b.height().max(1e-6));
    // As many pixels to the millimetre as the picture has where it lies.
    let dense = (m.px_w as f64 * m.px_h as f64 / (m.w * m.h * xf.det().abs()).max(1e-12)).sqrt();
    let dense = dense.min((MAX_PX / (w * h)).sqrt());
    let (px_w, px_h) = ((w * dense).ceil().max(1.0) as u32, (h * dense).ceil().max(1.0) as u32);
    let nothing: f32 = if m.invert { 0.0 } else { 255.0 };
    let mut gray = vec![0u8; px_w as usize * px_h as usize];
    use rayon::prelude::*;
    gray.par_chunks_mut(px_w as usize).enumerate().for_each(|(j, row)| {
        let y = b.min.y + (j as f64 + 0.5) / px_h as f64 * h;
        for (i, g) in row.iter_mut().enumerate() {
            let q = back.apply(bend.invert(Pt::new(b.min.x + (i as f64 + 0.5) / px_w as f64 * w, y)));
            *g = m.gray_at(q.x, q.y).unwrap_or(nothing).round() as u8;
        }
    });
    Some((ImageData { name: m.name.clone(), px_w, px_h, gray, w, h, invert: m.invert }, b.min))
}

/// `parts` bent by `angle` as one piece (0 makes them straight again), up–down or (`side`) left–right, with their ids, layers and groups.
/// Shapes that were bent together before are bent anew from what they were (also the other way: they have one arc). `draft`: only to be
/// shown while the angle is being chosen, so of a picture there is just its outline (its pixels are drawn on [`picture_grid`]).
pub fn bend_shapes(parts: &[&Shape], angle: f64, side: bool, draft: bool) -> Vec<Shape> {
    if let Some(s) = lone_text(parts) {
        let mut s = s.clone();
        if let Kind::Text(t) = &mut s.kind {
            t.bend = angle;
            t.bend_side = side && angle != 0.0;
        }
        return vec![s];
    }
    let Some(f) = frame_of(parts, side) else { return parts.iter().map(|s| (*s).clone()).collect() };
    let again = common(parts).is_some();
    let bend = Bend::new(&f.b, f.line, angle);
    let (into, back) = (into_side(side), side_turn(side));
    let one = |s: &Shape| -> Shape {
        // What it was, and what was done to it since.
        let (kind, xf, since) = match s.bent_from().filter(|_| again) {
            Some(b) => (&b.kind, b.xf, b.after.then(s.xf)),
            None => (&s.kind, s.xf, Xf::IDENTITY),
        };
        let Some(bend) = &bend else { return Shape { kind: kind.clone(), xf: xf.then(since), bent: None, ..s.clone() } };
        // Bent in the frame, and back into the drawing: a picture lies in the frame where its corner went, outlines are turned back.
        let lxf = if side { xf.then(into) } else { xf };
        let (made, place) = match kind {
            Kind::Image(m) if !draft => match picture(m, &lxf, bend) {
                Some((m, p)) => (Kind::Image(m), Xf::translate(p.x, p.y).then(back)),
                None => return s.clone(),
            },
            _ => {
                let cs = outlines(kind, &lxf).iter().map(|c| bend.contour(c)).map(|c| if side { c.transformed(&back) } else { c }).collect();
                (Kind::Bezier(cs), Xf::translate(0.0, 0.0))
            }
        };
        let after = if side { place.inverse().unwrap_or(Xf::IDENTITY) } else { Xf::translate(-place.e, -place.f) };
        let bent = Bent { angle, frame: f.b, kind: kind.clone(), xf, after, mark: mark(&made), side };
        Shape { kind: made, xf: place.then(since), bent: Some(Box::new(bent)), ..s.clone() }
    };
    parts.iter().map(|s| one(s)).collect()
}

/// The columns and the rows of the fields of [`picture_grid`].
pub const GRID: (usize, usize) = (64, 12);

/// Where the points of a grid over a picture (row by row, one more than the fields each way) go when the picture is bent by `angle`
/// up–down or (`side`) left–right with the others of `parts`: the place in the drawing, and the place in the picture as it is now (0 to
/// 1 each way).
pub fn picture_grid(parts: &[&Shape], s: &Shape, angle: f64, side: bool) -> Option<Vec<(Pt, Pt)>> {
    let Kind::Image(now) = &s.kind else { return None };
    let f = frame_of(parts, side)?;
    let was = s.bent_from().filter(|_| common(parts).is_some());
    let (kind, xf, since) = was.map_or((&s.kind, s.xf, Xf::IDENTITY), |b| (&b.kind, b.xf, b.after.then(s.xf)));
    let Kind::Image(m) = kind else { return None };
    // A point bent in the frame of its arc and back into the drawing.
    let bent = |p: Pt, bend: Option<Bend>, way: bool| bend.map_or(p, |b| side_turn(way).apply(b.apply(into_side(way).apply(p))));
    let old = was.map(|b| (Bend::of_box(&b.frame, b.angle), b.side));
    let new = Bend::new(&f.b, f.line, angle);
    let back = s.xf.inverse()?;
    let mut out = Vec::with_capacity((GRID.0 + 1) * (GRID.1 + 1));
    for j in 0..=GRID.1 {
        for i in 0..=GRID.0 {
            let p = xf.apply(Pt::new(m.w * i as f64 / GRID.0 as f64, m.h * j as f64 / GRID.1 as f64));
            let q = back.apply(since.apply(old.map_or(p, |(b, way)| bent(p, b, way))));
            out.push((since.apply(bent(p, new, side)), Pt::new(q.x / now.w, q.y / now.h)));
        }
    }
    Some(out)
}

/// Make a bent picture a negative, or not any more; its arc stays. False when the shape is no bent picture.
pub fn set_negative(s: &mut Shape, negative: bool) -> bool {
    let Some(mut was) = s.bent_from().cloned() else { return false };
    let Kind::Image(m) = &mut was.kind else { return false };
    m.invert = negative;
    let Some((now, _)) = Bend::of_box(&was.frame, was.angle).and_then(|b| picture(m, &was.xf.then(into_side(was.side)), &b)) else { return false };
    s.kind = Kind::Image(now);
    was.mark = mark(&s.kind);
    s.bent = Some(Box::new(was));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(id: u64, kind: Kind, xf: Xf) -> Shape {
        let mut s = crate::scene::Scene::default();
        s.add(0, kind, xf);
        Shape { id, ..s.shapes.remove(0) }
    }

    fn close(a: &Shape, b: &Shape) -> bool {
        let (p, q) = (outlines(&a.kind, &a.xf), outlines(&b.kind, &b.xf));
        p.len() == q.len() && p.iter().zip(&q).all(|(c, d)| c.nodes.len() == d.nodes.len() && c.nodes.iter().zip(&d.nodes).all(|(m, n)| (m.p.x - n.p.x).hypot(m.p.y - n.p.y) < 1e-6))
    }

    #[test]
    fn a_bent_point_goes_back_where_it_was() {
        for angle in [70.0, -70.0, 300.0, -300.0] {
            let bend = Bend::of_box(&rect(0.0, 0.0, 100.0, 20.0), angle).unwrap();
            for p in [Pt::new(0.0, 0.0), Pt::new(100.0, 20.0), Pt::new(50.0, 3.0), Pt::new(80.0, 19.0)] {
                let q = bend.invert(bend.apply(p));
                assert!((p.x - q.x).hypot(p.y - q.y) < 1e-9, "{angle}: {p:?} {q:?}");
            }
        }
    }

    /// The arc can be changed and taken away as often as one likes, also after the shapes were moved, turned and saved: nothing is bent
    /// twice, and a rectangle is a rectangle again.
    #[test]
    fn shapes_are_bent_anew_from_what_they_were() {
        let parts = [shape(1, Kind::Rect { w: 40.0, h: 10.0 }, Xf::translate(5.0, 5.0)), shape(2, Kind::Ellipse { w: 20.0, h: 10.0 }, Xf::translate(60.0, 5.0)), shape(3, Kind::Text(Default::default()), Xf::translate(90.0, 12.0))];
        let refs = |v: &[Shape]| -> Vec<Shape> { v.to_vec() };
        let at = |v: &[Shape], a: f64| bend_shapes(&v.iter().collect::<Vec<_>>(), a, false, false);
        let first = at(&parts, 80.0);
        assert!(first.iter().all(|s| matches!(s.kind, Kind::Bezier(_)) && s.bent_from().is_some_and(|b| b.angle == 80.0)));
        assert_eq!(frame_of(&first.iter().collect::<Vec<_>>(), false).unwrap().angle, 80.0);
        let moved = Xf::rotate(0.4).then(Xf::translate(7.0, -3.0));
        let mut now = refs(&first);
        now.iter_mut().for_each(|s| s.xf = s.xf.then(moved));
        // As a file keeps them.
        let mut now: Vec<Shape> = serde_json::from_str(&serde_json::to_string(&now).unwrap()).unwrap();
        // The node tool puts the transform into the outlines.
        now[1].to_bezier();
        assert_eq!(now[1].xf, Xf::IDENTITY);
        for angle in [-30.0, 120.0] {
            now = at(&now, angle);
            for (s, p) in now.iter().zip(at(&parts, angle)) {
                assert!(close(s, &Shape { xf: p.xf.then(moved), ..p }), "{angle}");
            }
        }
        for (s, p) in at(&now, 0.0).iter().zip(&parts) {
            assert!(s.kind == p.kind && s.bent.is_none() && close(s, &Shape { xf: p.xf.then(moved), ..p.clone() }));
        }
        // Changed by hand: it is bent from what it is now.
        if let Kind::Bezier(cs) = &mut now[0].kind {
            cs[0].nodes[0].p.x += 0.001;
        }
        assert!(now[0].bent_from().is_none());
        let f = frame_of(&now.iter().collect::<Vec<_>>(), false).unwrap();
        assert!(f.angle == 0.0 && f.xf == Xf::IDENTITY);
        // A text by itself stays one.
        let t = at(&parts[2..], 50.0);
        assert!(matches!(&t[0].kind, Kind::Text(t) if t.bend == 50.0) && t[0].bent.is_none());
    }

    #[test]
    fn a_picture_is_bent_and_made_straight_again() {
        for invert in [false, true] {
            let (ink, none) = if invert { (255u8, 0u8) } else { (0, 255) };
            let m = ImageData { name: "a".into(), px_w: 100, px_h: 20, gray: vec![ink; 2000], w: 100.0, h: 20.0, invert };
            let s = shape(1, Kind::Image(m.clone()), Xf::translate(10.0, 10.0));
            let bent = &bend_shapes(&[&s], 90.0, false, false)[0];
            let Kind::Image(b) = &bent.kind else { panic!("still a picture") };
            assert!(b.h > 30.0 && b.gray[0] != ink && b.gray.contains(&none));
            let dark = |p: Pt| {
                let q = bent.xf.inverse().unwrap().apply(p);
                b.darkness_at(q.x, q.y)
            };
            assert!(dark(Pt::new(60.0, 20.0)) > 0.99, "the middle stays");
            let bend = Bend::of_box(&rect(10.0, 10.0, 110.0, 30.0), 90.0).unwrap();
            assert!(dark(bend.apply(Pt::new(13.0, 20.0))) > 0.99 && dark(bend.apply(Pt::new(13.0, 45.0))) < 0.01);
            assert!(matches!(&bend_shapes(&[&s], 90.0, false, true)[0].kind, Kind::Bezier(c) if c.len() == 1), "its outline");
            // The grid of the bent picture, bent on: the same corner of the picture comes to the new place.
            let grid = picture_grid(&[bent], bent, 40.0, false).unwrap();
            let other = Bend::of_box(&rect(10.0, 10.0, 110.0, 30.0), 40.0).unwrap().apply(Pt::new(10.0, 10.0));
            assert!((grid[0].0.x - other.x).hypot(grid[0].0.y - other.y) < 1e-6 && grid.iter().all(|(_, t)| (-1e-3..=1.001).contains(&t.x) && (-1e-3..=1.001).contains(&t.y)));
            let mut turned = bent.clone();
            assert!(set_negative(&mut turned, !invert) && turned.bent_from().is_some());
            assert!(matches!(&turned.kind, Kind::Image(t) if t.invert != invert && t.darkness_at(0.0, t.h - 0.1) < 0.01), "nothing beside it, as before");
            let back = &bend_shapes(&[bent], 0.0, false, false)[0];
            assert!(back.kind == s.kind && back.bent.is_none());
        }
    }

    /// The arc left–right is the arc up–down turned: the middle line keeps its length, the arch bulges to the left, and a shape has one
    /// arc, so bending it the other way starts from what it was.
    #[test]
    fn an_arc_left_to_right_is_the_same_turned_and_one_arc_replaces_the_other() {
        let r = shape(1, Kind::Rect { w: 10.0, h: 100.0 }, Xf::translate(20.0, 30.0));
        let f = frame_of(&[&r], true).unwrap();
        assert!(f.side && (f.up().x + 1.0).abs() < 1e-12 && f.up().y.abs() < 1e-12, "the arch goes to the left: {:?}", f.up());
        assert!((f.length() - 100.0).abs() < 1e-9 && f.angle == 0.0);
        let side = bend_shapes(&[&r], 90.0, true, false);
        let b = side[0].bounds().unwrap();
        // The middle stays, the ends go to the right and come nearer.
        assert!((b.min.x - 20.0).abs() < 1e-3 && b.max.x > 35.0, "{b:?}");
        assert!(b.min.y > 30.5 && b.max.y < 129.5 && ((b.min.y + b.max.y) / 2.0 - 80.0).abs() < 1e-3, "{b:?}");
        let known = known_frame(&[&side[0]]).unwrap();
        assert!(known.side && known.angle == 90.0 && side[0].bent_from().is_some_and(|b| b.side));
        assert!(serde_json::to_string(&side[0]).unwrap().contains("\"side\":true"));
        assert!(!serde_json::to_string(&bend_shapes(&[&r], 90.0, false, false)[0]).unwrap().contains("\"side\""), "up–down is saved as before");
        // The other way: from the rectangle as it was, not from the bent one.
        let f = frame_of(&[&side[0]], false).unwrap();
        assert!(!f.side && f.angle == 0.0 && (f.length() - 10.0).abs() < 1e-6);
        let other = bend_shapes(&[&side[0]], 40.0, false, false);
        assert!(close(&other[0], &bend_shapes(&[&r], 40.0, false, false)[0]));
        let back = &bend_shapes(&[&side[0]], 0.0, true, false)[0];
        assert!(back.kind == r.kind && back.bent.is_none() && close(back, &r));
        // A picture: bent left–right and straight again.
        let m = ImageData { name: "a".into(), px_w: 20, px_h: 100, gray: vec![0; 2000], w: 20.0, h: 100.0, invert: false };
        let p = shape(2, Kind::Image(m), Xf::translate(10.0, 10.0));
        let bent = &bend_shapes(&[&p], 60.0, true, false)[0];
        let Kind::Image(img) = &bent.kind else { panic!("still a picture") };
        let dark = |q: Pt| {
            let q = bent.xf.inverse().unwrap().apply(q);
            img.darkness_at(q.x, q.y)
        };
        assert!(dark(Pt::new(20.0, 60.0)) > 0.99, "the middle stays");
        let grid = picture_grid(&[bent], bent, 60.0, true).unwrap();
        assert!(grid.iter().all(|(_, t)| (-1e-3..=1.001).contains(&t.x) && (-1e-3..=1.001).contains(&t.y)));
        let mut neg = bent.clone();
        assert!(set_negative(&mut neg, true) && neg.bent_from().is_some_and(|b| b.side));
        assert!(bend_shapes(&[bent], 0.0, true, false)[0].kind == p.kind);
        // A text keeps its arc among its settings, one way or the other.
        let t = shape(3, Kind::Text(crate::text::TextData { text: "Ab\ncd".into(), ..Default::default() }), Xf::IDENTITY);
        let tb = &bend_shapes(&[&t], 50.0, true, false)[0];
        assert!(matches!(&tb.kind, Kind::Text(d) if d.bend == 50.0 && d.bend_side));
        let kf = known_frame(&[tb]).unwrap();
        assert!(kf.side && kf.angle == 50.0 && frame_of(&[tb], false).is_some_and(|f| f.angle == 0.0 && !f.side));
        assert!(matches!(&bend_shapes(&[tb], 0.0, true, false)[0].kind, Kind::Text(d) if d.bend == 0.0 && !d.bend_side));
        let Kind::Text(d) = &tb.kind else { unreachable!() };
        let straight = box_of(&crate::text::contours(&crate::text::TextData { bend: 0.0, bend_side: false, ..d.clone() })).unwrap();
        let curved = box_of(&crate::text::contours(d)).unwrap();
        // Bent across its lines: the outer side (the left) is longer, so it grows both ways.
        assert!(curved.width() > straight.width() + 0.2 && curved.height() > straight.height() + 0.5, "{straight:?} {curved:?}");
    }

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

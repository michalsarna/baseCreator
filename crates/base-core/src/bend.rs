//! Bending outlines into an arc: the line across the middle of the drawing becomes a part of a circle and keeps its length, what is
//! above and below it fans out and in. A text bent like that reads along the arc, with joined letters still joined.
use crate::bezier::{Contour, Node};
use crate::geom::{Pt, Rect, Xf};
use crate::image::ImageData;
use crate::scene::{Kind, Shape};
use serde::{Deserialize, Serialize};

/// A piece of a curve is at most this much of the arc (radians), so that the bent curve keeps close to the true one.
const PIECE: f64 = std::f64::consts::PI / 18.0;

/// One bend: `x` runs along the arc from `mid.x`, which stays where it is, `y` across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    /// The point that stays where it is: the middle of the line that keeps its length.
    mid: Pt,
    /// The radius of that line, in the units of the drawing; above 0 the middle is the highest point (an arch), below 0 the lowest
    /// (a smile).
    radius: f64,
    /// How much of the turn of the arc what lies across it takes part in: 1 is the true arc, where everything fans out; less where that
    /// would squeeze the inner side to nothing (bent along its short side), at 0 every line across the arc would only be shifted.
    fan: f64,
    /// Half the angle of the arc (radians).
    half: f64,
}

/// How much of its length the inner side of a drawing `w` long along the arc may lose, when it reaches `reach` from its middle line: next
/// to all for one that is long (a text round a circle), half for one that is bent along its short side.
fn squeeze(w: f64, reach: f64) -> f64 {
    0.5 + 0.48 * (w / reach - 1.0).clamp(0.0, 1.0)
}

/// The largest angle (degrees, whatever its sign) a drawing `w` wide that reaches `reach` from its middle line can be bent by: a full
/// circle, or less when its inner side would fold over the centre.
pub fn max_angle(w: f64, reach: f64) -> f64 {
    if reach <= 1e-9 {
        return 360.0;
    }
    let q = squeeze(w, reach);
    (q * w / reach + 2.0 * (q + 0.1).min(1.0).acos()).to_degrees().min(360.0)
}

impl Bend {
    /// Bend what lies in the box `b` by `angle` degrees, the height `line` keeping its length: above 0 the ends go down, below 0 they go
    /// up. `None` when there is nothing to bend (no angle, no width). The angle is kept to what [`max_angle`] allows.
    pub fn new(b: &Rect, line: f64, angle: f64) -> Option<Bend> {
        let w = b.max.x - b.min.x;
        // The side towards the centre of the circle.
        let reach = if angle > 0.0 { b.max.y - line } else { line - b.min.y };
        let top = max_angle(w, reach);
        let angle = angle.clamp(-top, top).to_radians();
        let lost = angle.abs() * reach / w.max(1e-9);
        let fan = (squeeze(w, reach.max(1e-9)) / lost.max(1e-12)).min(1.0);
        (w > 1e-9 && angle.abs() > 1e-5 && angle.is_finite()).then(|| Bend { mid: Pt::new((b.min.x + b.max.x) / 2.0, line), radius: w / angle, fan, half: angle.abs() / 2.0 })
    }

    /// Where a point goes (the drawing runs downwards: `y` grows down).
    pub fn apply(&self, p: Pt) -> Pt {
        let a = (p.x - self.mid.x) / self.radius;
        let ((s, c), (fs, fc)) = (a.sin_cos(), (a * self.fan).sin_cos());
        let over = self.mid.y - p.y;
        Pt::new(self.mid.x + self.radius * s + over * fs, self.mid.y + self.radius - self.radius * c - over * fc)
    }

    /// The point that [`Bend::apply`] puts at `q`; a point beside the drawing for a `q` that nothing comes to.
    pub fn invert(&self, q: Pt) -> Pt {
        let (x, y) = (q.x - self.mid.x, self.mid.y + self.radius - q.y);
        if self.fan >= 1.0 {
            // On the far side of the circle the one nearer to the middle.
            let side = self.radius.signum();
            return Pt::new(self.mid.x + self.radius * (x * side).atan2(y * side), self.mid.y + self.radius - x.hypot(y) * side);
        }
        // The angle at which `q` lies on the line across the arc: between a little before its start and a little after its end.
        let end = self.half * 1.05;
        let look = |a: f64| {
            let ((s, c), (fs, fc)) = (a.sin_cos(), (a * self.fan).sin_cos());
            let (dx, dy) = (x - self.radius * s, y - self.radius * c);
            // How far along the arc it still is, how far across, and how fast the first changes.
            let over = dx * fs + dy * fc;
            (dx * fc - dy * fs, over, -(self.radius * ((1.0 - self.fan) * a).cos() + self.fan * over))
        };
        let (mut lo, mut hi) = (-end, end);
        let up = look(lo).0 > 0.0;
        if up == (look(hi).0 > 0.0) {
            return Pt::new(self.mid.x + self.radius * end, self.mid.y);
        }
        let mut a = 0.0;
        for _ in 0..60 {
            let (f, _, slope) = look(a);
            if f.abs() < 1e-10 {
                break;
            }
            if (f > 0.0) == up { lo = a } else { hi = a }
            let next = a - f / slope;
            a = if next > lo && next < hi { next } else { (lo + hi) / 2.0 };
        }
        Pt::new(self.mid.x + self.radius * a, self.mid.y - look(a).1)
    }

    /// Where the step `v` from the point `p` goes, as long as it is small.
    fn step(&self, p: Pt, v: Pt) -> Pt {
        let a = (p.x - self.mid.x) / self.radius;
        let ((s, c), (fs, fc)) = (a.sin_cos(), (a * self.fan).sin_cos());
        let k = (self.mid.y - p.y) * self.fan / self.radius;
        Pt::new((c + k * fc) * v.x - fs * v.y, (s + k * fs) * v.x + fc * v.y)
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

/// The angles (degrees) of the two arcs of a shape: `up` runs along it, above 0 its middle goes up (an arch), below 0 down (a smile);
/// `side` runs from top to bottom, above 0 its middle goes to the right, below 0 to the left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Arcs {
    pub up: f64,
    pub side: f64,
}

impl Arcs {
    /// The arc up–down or (`side`) the one left–right.
    pub fn get(&self, side: bool) -> f64 {
        if side { self.side } else { self.up }
    }

    /// With one of the arcs changed; the other stays.
    pub fn with(self, side: bool, angle: f64) -> Arcs {
        if side { Arcs { side: angle, ..self } } else { Arcs { up: angle, ..self } }
    }

    pub fn is_straight(&self) -> bool {
        self.up == 0.0 && self.side == 0.0
    }
}

/// A quarter turn: in the turned drawing the arc left–right is one up–down (right is up there). Written out, so that nothing straight gets
/// a crooked last digit.
const TURN: Xf = Xf { a: 0.0, b: -1.0, c: 1.0, d: 0.0, e: 0.0, f: 0.0 };
const TURN_BACK: Xf = Xf { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 0.0, f: 0.0 };

/// The way a drawing is bent by its two arcs: up–down first, and what comes of it left–right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bends {
    up: Option<Bend>,
    side: Option<Bend>,
    /// The box the arc left–right is measured on, turned: the one round the drawing bent up–down.
    turned: Rect,
}

impl Bends {
    /// Bend what lies in the box `b`, where the height `line` keeps its length.
    pub fn new(b: &Rect, line: f64, arcs: Arcs) -> Bends {
        let up = Bend::new(b, line, arcs.up);
        const N: usize = 48;
        let edge = (0..=N).flat_map(|i| {
            let (x, y) = (b.min.x + b.width() * i as f64 / N as f64, b.min.y + b.height() * i as f64 / N as f64);
            [Pt::new(x, b.min.y), Pt::new(x, b.max.y), Pt::new(b.min.x, y), Pt::new(b.max.x, y)]
        });
        let one = |p: Pt| Rect { min: p, max: p };
        let turned = edge.map(|p| one(TURN.apply(up.map_or(p, |u| u.apply(p))))).reduce(Rect::union).unwrap_or(*b);
        Bends { up, side: Bend::new(&turned, (turned.min.y + turned.max.y) / 2.0, arcs.side), turned }
    }

    /// Nothing is bent.
    pub fn is_straight(&self) -> bool {
        self.up.is_none() && self.side.is_none()
    }

    pub fn apply(&self, p: Pt) -> Pt {
        let p = self.up.map_or(p, |b| b.apply(p));
        self.side.map_or(p, |b| TURN_BACK.apply(b.apply(TURN.apply(p))))
    }

    /// The point that [`Bends::apply`] puts at `q` (one beside the drawing when none does).
    pub fn invert(&self, q: Pt) -> Pt {
        let q = self.side.map_or(q, |b| TURN_BACK.apply(b.invert(TURN.apply(q))));
        self.up.map_or(q, |b| b.invert(q))
    }

    /// How much what lies at `p` is turned (radians).
    pub fn turn_at(&self, p: Pt) -> f64 {
        let along = Pt::new(1.0, 0.0);
        let (q, v) = self.up.map_or((p, along), |b| (b.apply(p), b.step(p, along)));
        let v = self.side.map_or(v, |b| TURN_BACK.apply(b.step(TURN.apply(q), TURN.apply(v))));
        v.y.atan2(v.x)
    }

    /// An outline bent.
    pub fn contour(&self, c: &Contour) -> Contour {
        let up = self.up.map(|b| b.contour(c));
        let c = up.as_ref().unwrap_or(c);
        self.side.map_or_else(|| c.clone(), |b| b.contour(&c.transformed(&TURN)).transformed(&TURN_BACK))
    }
}

/// The box of outlines (their curves taken closely); `None` for none.
pub fn box_of(cs: &[Contour]) -> Option<Rect> {
    cs.iter().filter_map(|c| c.flatten(0.02).bounds()).reduce(Rect::union)
}

/// What a bent shape was before, kept with it: its arc can be changed or taken away later, as often as one likes, and nothing is bent
/// twice. The shape itself is the bent one, so everything that reads a drawing needs to know nothing of this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bent {
    /// The arc up–down (see [`Arcs::up`]).
    pub angle: f64,
    /// The arc left–right (see [`Arcs::side`]). Not written when there is none.
    #[serde(default, skip_serializing_if = "crate::text::is_zero")]
    pub across: f64,
    /// The box of all that was bent together, before it was bent.
    pub frame: Rect,
    /// The shape before it was bent, as it lay then.
    pub kind: Kind,
    pub xf: Xf,
    /// What was done to the outlines of the shape since they were bent (its `xf` comes after that).
    pub after: Xf,
    /// A sum over the bent outlines: another one now means that they were changed by hand, and this is of no use any more.
    mark: f64,
}

/// See [`Bent::mark`]. A float can come back from a file with another last digit, so two marks are never compared exactly.
pub(crate) fn mark(k: &Kind) -> f64 {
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

/// Is `m` the mark of these outlines?
pub(crate) fn same_mark(m: f64, k: &Kind) -> bool {
    let now = mark(k);
    (m - now).abs() <= 1e-12 * (1.0 + now.abs())
}

impl Bent {
    fn arcs(&self) -> Arcs {
        Arcs { up: self.angle, side: self.across }
    }

    /// The way it was bent.
    fn bends(&self) -> Bends {
        Bends::new(&self.frame, (self.frame.min.y + self.frame.max.y) / 2.0, self.arcs())
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

impl Shape {
    /// What the shape was before it was bent; `None` when it is not bent, or was changed by hand since.
    pub fn bent_from(&self) -> Option<&Bent> {
        self.bent.as_deref().filter(|b| same_mark(b.mark, &self.kind))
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
    /// The arcs now.
    pub arcs: Arcs,
}

impl Frame {
    /// That of shapes without an arc, which have the box `b`.
    pub fn straight(b: Rect) -> Frame {
        Frame { b, line: (b.min.y + b.max.y) / 2.0, xf: Xf::IDENTITY, arcs: Arcs::default() }
    }

    /// The box the arc up–down or (`side`) left–right is measured on, with the line in it that keeps its length: for the second one turned,
    /// and round the drawing as the first one bends it.
    fn base(&self, side: bool) -> (Rect, f64) {
        if !side {
            return (self.b, self.line);
        }
        let b = Bends::new(&self.b, self.line, self.arcs).turned;
        (b, (b.min.y + b.max.y) / 2.0)
    }

    /// How long the line is that becomes the arc, in the drawing.
    pub fn length(&self, side: bool) -> f64 {
        let along = if side { self.xf.c.hypot(self.xf.d) } else { self.xf.a.hypot(self.xf.b) };
        self.base(side).0.width() * along
    }

    /// The least and the largest angle of an arc (whole degrees), beside the other one as it is.
    pub fn limits(&self, side: bool) -> (f64, f64) {
        let (b, line) = self.base(side);
        (-max_angle(b.width(), line - b.min.y).floor(), max_angle(b.width(), b.max.y - line).floor())
    }

    /// The line that keeps its length, bent by the arc up–down or (`side`) left–right, as it lies in the drawing.
    pub fn arc(&self, side: bool) -> Vec<Pt> {
        let bends = Bends::new(&self.b, self.line, self.arcs);
        let (b, line) = self.base(side);
        let at = |p: Pt| if side { TURN_BACK.apply(bends.side.map_or(p, |b| b.apply(p))) } else { bends.apply(p) };
        (0..=48).map(|i| self.xf.apply(at(Pt::new(b.min.x + b.width() * i as f64 / 48.0, line)))).collect()
    }

    /// The way the middle of an arc above 0 goes, in the drawing: up, or (`side`) to the right, turned with what is bent.
    pub fn up(&self, side: bool) -> Pt {
        let (x, y) = if side { (self.xf.a, self.xf.b) } else { (-self.xf.c, -self.xf.d) };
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
    let same = |b: &Bent| near(b.angle, first.angle) && near(b.across, first.across) && [(b.frame.min, first.frame.min), (b.frame.max, first.frame.max)].iter().all(|(p, q)| near(p.x, q.x) && near(p.y, q.y));
    parts[1..].iter().all(|s| s.bent_from().is_some_and(same)).then_some(first)
}

/// The outlines of a shape as they lie in the drawing.
fn outlines(kind: &Kind, xf: &Xf) -> Vec<Contour> {
    crate::scene::contours_of(kind).iter().map(|c| c.transformed(xf)).collect()
}

/// The shapes with their sharp corners, when any has rounded ones: the arc is that of the sharp shape, and the corners are rounded after it.
fn sharpened(parts: &[&Shape]) -> Option<Vec<Shape>> {
    parts.iter().any(|s| s.rounded_from().is_some()).then(|| parts.iter().map(|s| s.sharp().unwrap_or_else(|| (*s).clone())).collect())
}

/// What the arc of `parts` is measured on when they have one already (or are one text); quick, unlike [`frame_of`].
pub fn known_frame(parts: &[&Shape]) -> Option<Frame> {
    if let Some(sharp) = sharpened(parts) {
        return known_frame(&sharp.iter().collect::<Vec<_>>());
    }
    let f = if let Some(s) = lone_text(parts) {
        let Kind::Text(t) = &s.kind else { return None };
        let (b, line) = crate::text::straight_box(t)?;
        Frame { b, line, xf: s.xf, arcs: t.arcs() }
    } else {
        let b = common(parts)?;
        Frame { b: b.frame, line: (b.frame.min.y + b.frame.max.y) / 2.0, xf: b.after.then(parts[0].xf), arcs: b.arcs() }
    };
    (f.b.width().max(f.b.height()) > 1e-6).then_some(f)
}

/// What the arc of `parts` is measured on; `None` when there is nothing to bend.
pub fn frame_of(parts: &[&Shape]) -> Option<Frame> {
    if let Some(sharp) = sharpened(parts) {
        return frame_of(&sharp.iter().collect::<Vec<_>>());
    }
    if lone_text(parts).is_some() || common(parts).is_some() {
        return known_frame(parts);
    }
    let b = parts.iter().filter_map(|s| box_of(&outlines(&s.kind, &s.xf))).reduce(Rect::union)?;
    (b.width().max(b.height()) > 1e-6).then(|| Frame::straight(b))
}

/// The most pixels of a bent picture.
const MAX_PX: f64 = 16.0e6;

/// A picture bent, and where its corner goes. What lies beside the bent picture is nothing: white, or black in a negative.
fn picture(m: &ImageData, xf: &Xf, bend: &Bends) -> Option<(ImageData, Pt)> {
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

/// `parts` bent by `arcs` as one piece (0 both ways makes them straight again), with their ids, layers and groups. Shapes that were bent together
/// before are bent anew from what they were. `draft`: only to be shown while the angle is being chosen, so of a picture there is just its
/// outline (its pixels are drawn on [`picture_grid`]).
pub fn bend_shapes(parts: &[&Shape], arcs: Arcs, draft: bool) -> Vec<Shape> {
    if let Some(sharp) = sharpened(parts) {
        let made = bend_shapes(&sharp.iter().collect::<Vec<_>>(), arcs, draft);
        return made.into_iter().zip(parts).map(|(m, s)| match s.corner_radius() {
            r if r > 0.0 => crate::round::round_shape(&m, r).0,
            _ => m,
        }).collect();
    }
    if let Some(s) = lone_text(parts) {
        let mut s = s.clone();
        if let Kind::Text(t) = &mut s.kind {
            (t.bend, t.bend_across) = (arcs.up, arcs.side);
        }
        return vec![s];
    }
    let Some(f) = frame_of(parts) else { return parts.iter().map(|s| (*s).clone()).collect() };
    let again = common(parts).is_some();
    let bend = Bends::new(&f.b, f.line, arcs);
    let one = |s: &Shape| -> Shape {
        // What it was, and what was done to it since.
        let (kind, xf, since) = match s.bent_from().filter(|_| again) {
            Some(b) => (&b.kind, b.xf, b.after.then(s.xf)),
            None => (&s.kind, s.xf, Xf::IDENTITY),
        };
        if bend.is_straight() {
            return Shape { kind: kind.clone(), xf: xf.then(since), bent: None, ..s.clone() };
        }
        let (made, corner) = match kind {
            Kind::Image(m) if !draft => match picture(m, &xf, &bend) {
                Some((m, p)) => (Kind::Image(m), p),
                None => return s.clone(),
            },
            _ => (Kind::Bezier(outlines(kind, &xf).iter().map(|c| bend.contour(c)).collect()), Pt::new(0.0, 0.0)),
        };
        let bent = Bent { angle: arcs.up, across: arcs.side, frame: f.b, kind: kind.clone(), xf, after: Xf::translate(-corner.x, -corner.y), mark: mark(&made) };
        Shape { kind: made, xf: Xf::translate(corner.x, corner.y).then(since), bent: Some(Box::new(bent)), ..s.clone() }
    };
    parts.iter().map(|s| one(s)).collect()
}

/// The columns and the rows of the fields of [`picture_grid`].
pub const GRID: (usize, usize) = (64, 12);

/// Where the points of a grid over a picture (row by row, one more than the fields each way) go when the picture is bent by `arcs`
/// with the others of `parts`: the place in the drawing, and the place in the picture as it is now (0 to 1 each way).
pub fn picture_grid(parts: &[&Shape], s: &Shape, arcs: Arcs) -> Option<Vec<(Pt, Pt)>> {
    let Kind::Image(now) = &s.kind else { return None };
    if let Some(sharp) = sharpened(parts) {
        return picture_grid(&sharp.iter().collect::<Vec<_>>(), s, arcs);
    }
    let f = frame_of(parts)?;
    let was = s.bent_from().filter(|_| common(parts).is_some());
    let (kind, xf, since) = was.map_or((&s.kind, s.xf, Xf::IDENTITY), |b| (&b.kind, b.xf, b.after.then(s.xf)));
    let Kind::Image(m) = kind else { return None };
    let (old, new) = (was.map(|b| b.bends()), Bends::new(&f.b, f.line, arcs));
    let back = s.xf.inverse()?;
    let mut out = Vec::with_capacity((GRID.0 + 1) * (GRID.1 + 1));
    for j in 0..=GRID.1 {
        for i in 0..=GRID.0 {
            let p = xf.apply(Pt::new(m.w * i as f64 / GRID.0 as f64, m.h * j as f64 / GRID.1 as f64));
            let q = back.apply(since.apply(old.map_or(p, |b| b.apply(p))));
            out.push((since.apply(new.apply(p)), Pt::new(q.x / now.w, q.y / now.h)));
        }
    }
    Some(out)
}

/// Make a bent picture a negative, or not any more; its arc stays. False when the shape is no bent picture.
pub fn set_negative(s: &mut Shape, negative: bool) -> bool {
    let Some(mut was) = s.bent_from().cloned() else { return false };
    let Kind::Image(m) = &mut was.kind else { return false };
    m.invert = negative;
    let bends = Bends::new(&was.frame, (was.frame.min.y + was.frame.max.y) / 2.0, Arcs { up: was.angle, side: was.across });
    let Some((now, _)) = picture(m, &was.xf, &bends) else { return false };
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

    fn of_box(b: &Rect, angle: f64) -> Option<Bend> {
        Bend::new(b, (b.min.y + b.max.y) / 2.0, angle)
    }

    fn up(angle: f64) -> Arcs {
        Arcs { up: angle, side: 0.0 }
    }

    fn close(a: &Shape, b: &Shape) -> bool {
        let (p, q) = (outlines(&a.kind, &a.xf), outlines(&b.kind, &b.xf));
        p.len() == q.len() && p.iter().zip(&q).all(|(c, d)| c.nodes.len() == d.nodes.len() && c.nodes.iter().zip(&d.nodes).all(|(m, n)| (m.p.x - n.p.x).hypot(m.p.y - n.p.y) < 1e-6))
    }

    #[test]
    fn a_bent_point_goes_back_where_it_was() {
        for angle in [70.0, -70.0, 300.0, -300.0] {
            let bend = of_box(&rect(0.0, 0.0, 100.0, 20.0), angle).unwrap();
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
        let at = |v: &[Shape], a: f64| bend_shapes(&v.iter().collect::<Vec<_>>(), up(a), false);
        let first = at(&parts, 80.0);
        assert!(first.iter().all(|s| matches!(s.kind, Kind::Bezier(_)) && s.bent_from().is_some_and(|b| b.angle == 80.0)));
        assert_eq!(frame_of(&first.iter().collect::<Vec<_>>()).unwrap().arcs, up(80.0));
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
        let f = frame_of(&now.iter().collect::<Vec<_>>()).unwrap();
        assert!(f.arcs.is_straight() && f.xf == Xf::IDENTITY);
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
            let bent = &bend_shapes(&[&s], up(90.0), false)[0];
            let Kind::Image(b) = &bent.kind else { panic!("still a picture") };
            assert!(b.h > 30.0 && b.gray[0] != ink && b.gray.contains(&none));
            let dark = |p: Pt| {
                let q = bent.xf.inverse().unwrap().apply(p);
                b.darkness_at(q.x, q.y)
            };
            assert!(dark(Pt::new(60.0, 20.0)) > 0.99, "the middle stays");
            let bend = of_box(&rect(10.0, 10.0, 110.0, 30.0), 90.0).unwrap();
            assert!(dark(bend.apply(Pt::new(13.0, 20.0))) > 0.99 && dark(bend.apply(Pt::new(13.0, 45.0))) < 0.01);
            assert!(matches!(&bend_shapes(&[&s], up(90.0), true)[0].kind, Kind::Bezier(c) if c.len() == 1), "its outline");
            // The grid of the bent picture, bent on: the same corner of the picture comes to the new place.
            let grid = picture_grid(&[bent], bent, up(40.0)).unwrap();
            let other = of_box(&rect(10.0, 10.0, 110.0, 30.0), 40.0).unwrap().apply(Pt::new(10.0, 10.0));
            assert!((grid[0].0.x - other.x).hypot(grid[0].0.y - other.y) < 1e-6 && grid.iter().all(|(_, t)| (-1e-3..=1.001).contains(&t.x) && (-1e-3..=1.001).contains(&t.y)));
            let mut turned = bent.clone();
            assert!(set_negative(&mut turned, !invert) && turned.bent_from().is_some());
            assert!(matches!(&turned.kind, Kind::Image(t) if t.invert != invert && t.darkness_at(0.0, t.h - 0.1) < 0.01), "nothing beside it, as before");
            let back = &bend_shapes(&[bent], up(0.0), false)[0];
            assert!(back.kind == s.kind && back.bent.is_none());
        }
    }

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { min: Pt::new(x0, y0), max: Pt::new(x1, y1) }
    }

    #[test]
    fn the_middle_stays_and_the_ends_go_down_or_up() {
        let b = rect(10.0, 20.0, 110.0, 30.0);
        for angle in [90.0, -90.0, 350.0, 5.0] {
            let bend = of_box(&b, angle).unwrap();
            let mid = bend.apply(Pt::new(60.0, 25.0));
            assert!(mid.dist(Pt::new(60.0, 25.0)) < 1e-9);
            let (l, r) = (bend.apply(Pt::new(10.0, 25.0)), bend.apply(Pt::new(110.0, 25.0)));
            assert!((l.y - r.y).abs() < 1e-9 && ((l.x + r.x) / 2.0 - 60.0).abs() < 1e-9, "even on both sides");
            assert_eq!(l.y > 25.0, angle > 0.0, "{angle}: above 0 the ends are lower on the page");
            // Up stays up in the middle.
            assert!(bend.apply(Pt::new(60.0, 20.0)).y < mid.y);
        }
        assert!(of_box(&b, 0.0).is_none());
        assert!(of_box(&rect(5.0, 0.0, 5.0, 10.0), 90.0).is_none(), "no width");
    }

    #[test]
    fn a_straight_line_becomes_an_arc_of_the_same_length() {
        let b = rect(0.0, 0.0, 100.0, 10.0);
        let line = Contour { nodes: vec![Node::corner(Pt::new(0.0, 5.0)), Node::corner(Pt::new(100.0, 5.0))], closed: false };
        for angle in [180.0, -180.0, 360.0] {
            let bent = of_box(&b, angle).unwrap().contour(&line);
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
        let bend = of_box(&b, -120.0).unwrap();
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
        assert!((100.0..150.0).contains(&top), "{top}");
        for angle in [30.0, -30.0, 90.0, 300.0, -300.0] {
            let bend = of_box(&b, angle).unwrap();
            assert!(bend.half * 2.0 <= top.to_radians() + 1e-9);
            // Left stays left on the inner side, which keeps some of its width: a letter there can still be read.
            for y in [0.0, 40.0] {
                let wide = bend.apply(Pt::new(10.0, y)).x - bend.apply(Pt::new(0.0, y)).x;
                assert!(wide > 2.5, "{angle}: {wide}");
            }
            for p in [Pt::new(0.0, 0.0), Pt::new(10.0, 40.0), Pt::new(2.0, 33.0), Pt::new(9.0, 1.0)] {
                assert!(bend.invert(bend.apply(p)).dist(p) < 1e-6, "{angle}: {p:?}");
            }
        }
    }

    /// The arc left–right is the arc up–down of the drawing turned a quarter, and the two are there together: each is changed and taken
    /// away without the other.
    #[test]
    fn an_arc_left_to_right_stands_beside_one_up_and_down() {
        let r = shape(1, Kind::Rect { w: 10.0, h: 60.0 }, Xf::translate(20.0, 5.0));
        let bend = |s: &Shape, up: f64, side: f64| bend_shapes(&[s], Arcs { up, side }, false).remove(0);
        let right = bend(&r, 0.0, 60.0);
        let b = right.bounds().unwrap();
        assert!((b.max.x - 30.0).abs() < 1e-3 && b.min.x < 15.0, "the middle stays, the ends go to the left: {b:?}");
        let left = bend(&r, 0.0, -60.0).bounds().unwrap();
        assert!((left.min.x - 20.0).abs() < 1e-3 && left.max.x > 35.0, "{left:?}");
        let both = bend(&right, 40.0, 60.0);
        assert!(both.bent_from().is_some_and(|b| (b.angle, b.across) == (40.0, 60.0)));
        assert!(close(&both, &bend(&r, 40.0, 60.0)) && !close(&both, &right), "from the rectangle, not from the bent one");
        assert!(close(&bend(&both, 0.0, 60.0), &right) && close(&bend(&both, 40.0, 0.0), &bend(&r, 40.0, 0.0)));
        assert!(bend(&both, 0.0, 0.0).kind == r.kind);
        // As a file keeps them; one without the second arc is read as before.
        let read: Shape = serde_json::from_str(&serde_json::to_string(&both).unwrap()).unwrap();
        assert!(close(&read, &both) && read.bent_from().is_some_and(|b| (b.angle, b.across) == (40.0, 60.0)));
        assert!(!serde_json::to_string(&bend(&r, 40.0, 0.0)).unwrap().contains("across"));
        // A point goes back where it was, and a small step at it is turned as `turn_at` says.
        for (up, side) in [(60.0, 60.0), (-90.0, 30.0), (0.0, 80.0), (200.0, -50.0)] {
            let b = Bends::new(&rect(0.0, 0.0, 60.0, 12.0), 6.0, Arcs { up, side });
            for p in [Pt::new(1.0, 1.0), Pt::new(30.0, 6.0), Pt::new(55.0, 11.0), Pt::new(12.0, 9.0)] {
                assert!(b.invert(b.apply(p)).dist(p) < 1e-6, "{up} {side} {p:?}");
                let (q, next) = (b.apply(p), b.apply(Pt::new(p.x + 1e-5, p.y)));
                assert!(((next.y - q.y).atan2(next.x - q.x) - b.turn_at(p)).abs() < 1e-3, "{up} {side} {p:?}");
            }
        }
        // A line standing upright has no arc up–down, but one left–right.
        let line = shape(2, Kind::Bezier(vec![Contour { nodes: vec![Node::corner(Pt::new(5.0, 0.0)), Node::corner(Pt::new(5.0, 40.0))], closed: false }]), Xf::IDENTITY);
        assert!(bend(&line, 0.0, 90.0).bounds().unwrap().width() > 4.0);
    }
}

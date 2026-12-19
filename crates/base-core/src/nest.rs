//! Nesting by the real outlines of the parts (true shape): the sheet is a grid of small cells, every part (grown by half the gap,
//! and a little more so that the grid never lets two parts touch) is a mask of the cells it covers, holes left open, and the parts
//! are put one after the other, the biggest first, at the first place from the top left where they fit, turned the way that
//! fits highest. A small part can so go into the hole of a big one, and an L into the corner of another. With [`ANY_ANGLE`] the
//! parts may be turned by any angle when that places more of them than quarter turns do.
use crate::geom::{Polyline, Pt, Rect, Xf};
use crate::ops;
use rayon::prelude::*;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::time::{Duration, Instant};

/// Instead of a number of turns: the parts may be turned by any angle.
pub const ANY_ANGLE: u32 = 0;

/// Cells of the sheet at most (the size of a cell follows from it, never finer than 0.25 mm).
const MAX_CELLS: f64 = 400_000.0;

/// Masks of all the parts together at most, for any angle: with many different parts each gets fewer angles.
const MAX_MASKS: usize = 6_000;

/// The ways by any angle that are not ready after this are given up (those by quarter turns never are).
const PATIENCE: Duration = Duration::from_secs(2);

/// The cells a part covers, row by row from the top: the runs `[from, to)` of covered cells of the row `r` are
/// `runs[rows[r]..rows[r + 1]]`.
struct Mask {
    rows: Vec<u32>,
    runs: Vec<(u32, u32)>,
    width: usize,
    /// The corner of the grown outline (where the cell 0, 0 begins) in the part's turned coordinates.
    corner: Pt,
}

impl Mask {
    fn height(&self) -> usize {
        self.rows.len() - 1
    }
    fn row(&self, r: usize) -> &[(u32, u32)] {
        &self.runs[self.rows[r] as usize..self.rows[r + 1] as usize]
    }
}

/// The mask of outlines that are grown already (even-odd over all the rings). A row is covered where its top, its middle or its
/// bottom is.
fn mask_of(grown: &[Polyline], cell: f64) -> Option<Mask> {
    let b = crate::design::box_of(grown)?;
    let width = ((b.max.x - b.min.x) / cell).ceil().max(1.0) as usize;
    let height = ((b.max.y - b.min.y) / cell).ceil().max(1.0) as usize;
    let line = |k: usize| {
        let top = b.min.y + (k / 3) as f64 * cell;
        match k % 3 {
            0 => top + 1e-7,
            1 => top + cell / 2.0,
            _ => top + cell - 1e-7,
        }
    };
    // Where the outline crosses each of the three lines of every row.
    let mut crossings: Vec<Vec<f64>> = vec![vec![]; height * 3];
    for r in grown {
        let n = r.pts.len();
        for i in 0..n {
            let (a, c) = (r.pts[i], r.pts[(i + 1) % n]);
            let (lo, hi) = (a.y.min(c.y), a.y.max(c.y));
            let from = (((lo - b.min.y) / cell).floor().max(0.0) as usize).min(height) * 3;
            let to = ((((hi - b.min.y) / cell).floor().max(0.0) as usize + 1) * 3).min(height * 3);
            for (k, xs) in crossings.iter_mut().enumerate().take(to).skip(from) {
                let y = line(k);
                if (a.y > y) != (c.y > y) {
                    xs.push(a.x + (y - a.y) * (c.x - a.x) / (c.y - a.y));
                }
            }
        }
    }
    let mut m = Mask { rows: vec![0], runs: vec![], width, corner: b.min };
    let mut cells: Vec<(u32, u32)> = vec![];
    for row in crossings.chunks_mut(3) {
        cells.clear();
        for xs in row {
            xs.sort_by(f64::total_cmp);
            for p in xs.chunks_exact(2) {
                let (from, to) = (((p[0] - b.min.x) / cell).floor().max(0.0) as u32, (((p[1] - b.min.x) / cell).ceil().max(0.0) as u32).min(width as u32));
                if to > from {
                    cells.push((from, to));
                }
            }
        }
        cells.sort_unstable();
        let start = m.runs.len();
        for &(from, to) in &cells {
            match m.runs[start..].last_mut() {
                Some(last) if from <= last.1 => last.1 = last.1.max(to),
                _ => m.runs.push((from, to)),
            }
        }
        m.rows.push(m.runs.len() as u32);
    }
    Some(m)
}

/// Where a mask fits on the sheet (row, column).
enum Fit {
    At((usize, usize)),
    /// Not in the rows looked at; it may from here on.
    NotBefore((usize, usize)),
    Never,
}

/// The sheet: for every cell how many free cells start there in its row, or, as a negative number, how many taken ones.
#[derive(Clone)]
struct Sheet {
    w: usize,
    h: usize,
    run: Vec<i32>,
}

impl Sheet {
    fn new(w: usize, h: usize) -> Sheet {
        let mut s = Sheet { w, h, run: vec![1; w * h] };
        for y in 0..h {
            s.recount(y);
        }
        s
    }
    /// Count a row again: the sign of each cell says whether it is free.
    fn recount(&mut self, y: usize) {
        let mut run = 0i32;
        for c in self.run[y * self.w..(y + 1) * self.w].iter_mut().rev() {
            run = if *c > 0 { run.max(0) + 1 } else { run.min(0) - 1 };
            *c = run;
        }
    }
    /// How many cells to the right the mask has to go at least to fit in these rows: 0 when it fits. `hard` is the row of the mask
    /// that did not fit last; the next place mostly fails in it too.
    fn step(&self, m: &Mask, cx: usize, cy: usize, hard: &mut usize) -> usize {
        for r in std::iter::once(*hard).chain(0..m.height()) {
            let line = (cy + r) * self.w + cx;
            for &(a, b) in m.row(r) {
                let at = line + a as usize;
                let free = self.run[at].max(0) as usize;
                if free < (b - a) as usize {
                    *hard = r;
                    // The taken cells that are in the way stay in the way until the run begins after them (the row of the sheet may
                    // end there instead; then it has no place in this row).
                    let x = cx + a as usize + free;
                    return free + if x < self.w { self.run[at + free].unsigned_abs() as usize } else { self.w };
                }
            }
        }
        0
    }
    /// The first place (row, column) from the top left, rows first, not before `from` and in no row after `last`.
    fn first_fit(&self, m: &Mask, from: (usize, usize), last: usize) -> Fit {
        if m.width > self.w || m.height() > self.h {
            return Fit::Never;
        }
        let end = self.h - m.height();
        let (mut cx, mut hard) = (from.1, 0);
        for cy in from.0..=end.min(last) {
            while cx + m.width <= self.w {
                match self.step(m, cx, cy, &mut hard) {
                    0 => return Fit::At((cy, cx)),
                    n => cx += n,
                }
            }
            cx = 0;
        }
        if last < end {
            Fit::NotBefore((from.0.max(last + 1), 0))
        } else {
            Fit::Never
        }
    }
    /// Take the cells of `m` put with its first cell at (`cx`, `cy`), which may lie off the sheet: only what is on it is taken.
    fn block(&mut self, m: &Mask, cx: isize, cy: isize) {
        for r in 0..m.height() {
            let y = cy + r as isize;
            if y < 0 || y >= self.h as isize {
                continue;
            }
            let y = y as usize;
            for &(a, b) in m.row(r) {
                let (from, to) = ((cx + a as isize).max(0), (cx + b as isize).min(self.w as isize));
                for x in from..to.max(from) {
                    self.run[y * self.w + x as usize] = -1;
                }
            }
            self.recount(y);
        }
    }
}

/// Where every part goes on the sheet `area`, at least `gap` apart, turned in `turns` equal steps of a full turn (1 = not
/// turned, 2 = also upside down, 4 = by quarters, 8 = by eighths, [`ANY_ANGLE`]): the transform to apply to the part, or `None` for a
/// part that does not fit (any more). The parts are in the coordinates of the sheet as they are now.
pub fn nest(parts: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Vec<Option<Xf>> {
    if turns == ANY_ANGLE {
        return most(parts, &[], area, gap, turns);
    }
    nest_ordered(parts, &[], area, gap, turns, Order::BiggestFirst)
}

/// In which order the parts are put on the sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    /// The biggest first (by the area of its box): the most of the sheet is used.
    BiggestFirst,
    /// The smallest first: the most parts fit.
    SmallestFirst,
}

/// Which of the turns of a part is taken.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    /// The one that lies highest.
    Top,
    /// The one that ends highest: it leaves the most of the sheet below it.
    Bottom,
}

/// A part as it lies on the sheet in one of its turns; the corner of the mask is counted from the middle of the part.
struct Turned {
    angle: f64,
    mask: Mask,
}

/// The sheet with what lies on it, and the parts in all their turns. Parts of the same outline share theirs.
struct Work {
    area: Rect,
    cell: f64,
    sheet: Sheet,
    /// For each part: its middle and which of `kinds` it is (`None`: it has no closed outline).
    parts: Vec<Option<(Pt, usize)>>,
    size: Vec<f64>,
    kinds: Vec<Vec<Turned>>,
}

/// The outline counted from the corner of its box, to a ten-thousandth of a millimetre: the same for copies of a part.
fn key_of(polys: &[Polyline], corner: Pt) -> Vec<(i64, i64)> {
    let r = |v: f64| (v * 1e4).round() as i64;
    let mut key = vec![];
    for p in polys {
        key.push((p.pts.len() as i64, i64::MIN));
        key.extend(p.pts.iter().map(|q| (r(q.x - corner.x), r(q.y - corner.y))));
    }
    key
}

/// The angles worth trying for a part that may be turned by any: equal steps, those that lay a long side of it along the sheet, and
/// those that lay its longest reach along a diagonal of the sheet.
fn any_angles(polys: &[Polyline], (aw, ah): (f64, f64), steps: usize) -> Vec<f64> {
    let mut v: Vec<f64> = (0..4).map(|k| TAU * k as f64 / 4.0).collect();
    let pts: Vec<(f64, f64)> = polys.iter().flat_map(|p| p.pts.iter().map(|q| (q.x, q.y))).collect();
    let hull = crate::hull::convex_hull(&pts);
    let n = hull.len();
    let mut edges: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % n]);
            ((b.0 - a.0).hypot(b.1 - a.1), (b.1 - a.1).atan2(b.0 - a.0))
        })
        .collect();
    let around: f64 = edges.iter().map(|e| e.0).sum();
    edges.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, at) in edges.iter().take(6).filter(|e| e.0 > around * 0.06) {
        v.extend((0..4).map(|k| TAU * k as f64 / 4.0 - at));
    }
    let mut reach = (0.0, 0.0);
    for (i, a) in hull.iter().enumerate() {
        for b in &hull[i + 1..] {
            let d = (b.0 - a.0).hypot(b.1 - a.1);
            if d > reach.0 + 1e-6 {
                reach = (d, (b.1 - a.1).atan2(b.0 - a.0));
            }
        }
    }
    // A bar longer than the diagonal less its own width lies a little off it: some degrees to both sides.
    let diagonal = ah.atan2(aw);
    for d in [diagonal, -diagonal] {
        for off in [0.0, -1.5, 1.5, -3.0, 3.0f64] {
            let at = d + off.to_radians() - reach.1;
            v.extend([at, at + TAU / 2.0]);
        }
    }
    v.extend((0..steps).map(|k| TAU * k as f64 / steps as f64));
    let mut out: Vec<f64> = vec![];
    for a in v {
        let a = a.rem_euclid(TAU);
        let near = |b: &f64| {
            let d = (a - b).abs();
            d.min(TAU - d) < 0.2f64.to_radians()
        };
        if !out.iter().any(near) {
            out.push(a);
        }
    }
    out
}

impl Work {
    fn new(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Option<Work> {
        let (aw, ah) = (area.max.x - area.min.x, area.max.y - area.min.y);
        if !(aw > 0.0 && ah > 0.0) {
            return None;
        }
        let cell = (aw * ah / MAX_CELLS).sqrt().max(0.25);
        let mut sheet = Sheet::new((aw / cell).floor() as usize, (ah / cell).floor() as usize);
        // Grown by half the gap on each part, and by most of a cell so that what the grid misses is never closer than the gap.
        let grow = gap.max(0.0) / 2.0 + cell * 0.75;
        let closed = |part: &[Polyline]| -> Vec<Polyline> { part.iter().filter(|p| p.closed && p.pts.len() >= 3).cloned().collect() };
        for o in obstacles {
            if let Some(m) = mask_of(&ops::offset(&closed(o), grow), cell) {
                let (cx, cy) = (((m.corner.x - area.min.x) / cell).floor() as isize, ((m.corner.y - area.min.y) / cell).floor() as isize);
                // One cell more on every side: the mask of the obstacle does not start on a line of the grid.
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    sheet.block(&m, cx + dx, cy + dy);
                }
            }
        }
        let size = parts.iter().map(|p| crate::design::box_of(p).map_or(0.0, |b| (b.max.x - b.min.x) * (b.max.y - b.min.y))).collect();
        let mut known: HashMap<Vec<(i64, i64)>, usize> = HashMap::new();
        let mut first: Vec<(Vec<Polyline>, Pt)> = vec![];
        let of: Vec<Option<(Pt, usize)>> = parts
            .iter()
            .map(|part| {
                let polys = closed(part);
                let b = crate::design::box_of(&polys)?;
                let kind = *known.entry(key_of(&polys, b.min)).or_insert(first.len());
                if kind == first.len() {
                    first.push((polys, b.center()));
                }
                Some((b.center(), kind))
            })
            .collect();
        let steps = (MAX_MASKS / first.len().max(1)).clamp(16, 72);
        let kinds = first
            .par_iter()
            .map(|(polys, centre)| {
                // About the middle of the part; grown once, then turned.
                let here = Xf::translate(-centre.x, -centre.y);
                let grown: Vec<Polyline> = ops::offset(polys, grow).iter().map(|p| p.transformed(&here)).collect();
                let angles = if turns == ANY_ANGLE { any_angles(polys, (aw, ah), steps) } else { (0..turns.clamp(1, 36)).map(|k| TAU * k as f64 / turns.clamp(1, 36) as f64).collect() };
                angles
                    .into_par_iter()
                    .filter_map(|angle| {
                        let turned: Vec<Polyline> = grown.iter().map(|p| p.transformed(&Xf::rotate(angle))).collect();
                        let mask = mask_of(&turned, cell)?;
                        (mask.width <= sheet.w && mask.height() <= sheet.h).then_some(Turned { angle, mask })
                    })
                    .collect()
            })
            .collect();
        Some(Work { area, cell, sheet, parts: of, size, kinds })
    }

    /// Put the parts on the sheet one after the other. `only`: the turns that may be used; `until`: given up then.
    fn place(&self, order: Order, choice: Choice, only: &dyn Fn(&Turned) -> bool, until: Option<Instant>) -> Option<Vec<Option<Xf>>> {
        let mut sheet = self.sheet.clone();
        let mut out = vec![None; self.parts.len()];
        let mut row: Vec<usize> = (0..self.parts.len()).collect();
        match order {
            Order::BiggestFirst => row.sort_by(|&a, &b| self.size[b].total_cmp(&self.size[a])),
            Order::SmallestFirst => row.sort_by(|&a, &b| self.size[a].total_cmp(&self.size[b])),
        }
        // The sheet only fills up: a copy of a part looks on from where the one before it fitted (`None`: it fits nowhere any more).
        let mut from: Vec<Vec<Option<(usize, usize)>>> = self.kinds.iter().map(|k| k.iter().map(|t| only(t).then_some((0, 0))).collect()).collect();
        for i in row {
            let Some((centre, kind)) = self.parts[i] else { continue };
            if until.is_some_and(|u| Instant::now() > u) {
                return None;
            }
            let mut best: Option<((usize, usize), usize)> = None;
            for (k, t) in self.kinds[kind].iter().enumerate() {
                let Some(at) = from[kind][k] else { continue };
                let score = |(cy, cx): (usize, usize)| match choice {
                    Choice::Top => (cy, cx),
                    Choice::Bottom => (cy + t.mask.height(), cx + t.mask.width),
                };
                // Not further than where it would be no better than the best turn so far.
                let last = match (best, choice) {
                    (None, _) => usize::MAX,
                    (Some(((row, _), _)), Choice::Top) => row,
                    (Some(((end, _), _)), Choice::Bottom) if end >= t.mask.height() => end - t.mask.height(),
                    _ => continue,
                };
                from[kind][k] = match sheet.first_fit(&t.mask, at, last) {
                    Fit::At(at) => {
                        if best.is_none_or(|(b, _)| score(at) < b) {
                            best = Some((score(at), k));
                        }
                        Some(at)
                    }
                    Fit::NotBefore(at) => Some(at),
                    Fit::Never => None,
                };
            }
            let Some((_, k)) = best else { continue };
            let (Some((cy, cx)), t) = (from[kind][k], &self.kinds[kind][k]) else { continue };
            sheet.block(&t.mask, cx as isize, cy as isize);
            let to = Pt::new(self.area.min.x + cx as f64 * self.cell, self.area.min.y + cy as f64 * self.cell);
            out[i] = Some(Xf::translate(-centre.x, -centre.y).then(Xf::rotate(t.angle)).then(Xf::translate(to.x - t.mask.corner.x, to.y - t.mask.corner.y)));
        }
        Some(out)
    }

    /// How good a placing is: how many parts are on the sheet, and how big they are together.
    fn score(&self, places: &[Option<Xf>]) -> (usize, f64) {
        (places.iter().filter(|p| p.is_some()).count(), places.iter().zip(&self.size).filter(|(p, _)| p.is_some()).map(|(_, s)| s).sum())
    }
}

/// Nest as [`nest`], around `obstacles` (outlines already on the sheet, in its coordinates, which no part may come nearer than `gap`),
/// the parts in the `order` given.
pub fn nest_ordered(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32, order: Order) -> Vec<Option<Xf>> {
    Work::new(parts, obstacles, area, gap, turns).map_or_else(|| vec![None; parts.len()], |w| w.place(order, Choice::Top, &|_| true, None).unwrap_or_default())
}

/// The better of two placings: the first one, unless the second has more parts on the sheet, or as many and bigger ones.
fn better<T>(a: (T, (usize, f64)), b: (T, (usize, f64))) -> (T, (usize, f64)) {
    if b.1 .0 > a.1 .0 || (b.1 .0 == a.1 .0 && b.1 .1 > a.1 .1 * (1.0 + 1e-9) + 1e-9) {
        b
    } else {
        a
    }
}

/// As many of the parts as fit, by their closed outlines.
fn most(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Vec<Option<Xf>> {
    let until = Instant::now() + PATIENCE;
    let plain = if turns == ANY_ANGLE { 4 } else { turns };
    let Some(w) = Work::new(parts, obstacles, area, gap, plain) else { return vec![None; parts.len()] };
    let by = |order| {
        let p = w.place(order, Choice::Top, &|_| true, None).unwrap_or_default();
        let s = w.score(&p);
        (p, s)
    };
    let best = better(by(Order::BiggestFirst), by(Order::SmallestFirst));
    let can = w.parts.iter().flatten().count();
    if turns != ANY_ANGLE || best.1 .0 == can {
        return best.0;
    }
    // By any angle, along both sides of the sheet: the sheet as it is, and turned by a quarter.
    let quarter = Xf { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 0.0, f: 0.0 };
    let back = Xf { a: 0.0, b: -1.0, c: 1.0, d: 0.0, e: 0.0, f: 0.0 };
    let turned = |set: &[Vec<Polyline>]| -> Vec<Vec<Polyline>> { set.iter().map(|part| part.iter().map(|p| p.transformed(&quarter)).collect()).collect() };
    let (c0, c1) = (quarter.apply(area.min), quarter.apply(area.max));
    let across = Rect { min: Pt::new(c0.x.min(c1.x), c0.y.min(c1.y)), max: Pt::new(c0.x.max(c1.x), c0.y.max(c1.y)) };
    let works = [Work::new(parts, obstacles, area, gap, ANY_ANGLE), Work::new(&turned(parts), &turned(obstacles), across, gap, ANY_ANGLE)];
    // The ways: every turn allowed, and, for few different parts, all of them in one turn and upside down to it (rows of slanted
    // parts that lie close to each other).
    let mut ways: Vec<(usize, Order, Choice, Option<f64>)> = vec![];
    for at in 0..2 {
        for choice in [Choice::Bottom, Choice::Top] {
            for order in [Order::BiggestFirst, Order::SmallestFirst] {
                ways.push((at, order, choice, None));
            }
        }
    }
    if let Some(w) = works[0].as_ref().filter(|w| w.kinds.len() <= 3) {
        let mut tried: Vec<f64> = vec![];
        for t in w.kinds.iter().flatten() {
            let a = t.angle.rem_euclid(TAU / 2.0);
            if !tried.iter().any(|b| (a - b).abs() < 1e-6) {
                tried.push(a);
                ways.extend([(0, Order::BiggestFirst, Choice::Top, Some(a)), (1, Order::BiggestFirst, Choice::Top, Some(a))]);
            }
        }
    }
    let found: Vec<(Vec<Option<Xf>>, (usize, f64))> = ways
        .par_iter()
        .filter_map(|&(at, order, choice, only)| {
            let w = works[at].as_ref()?;
            let pair = |t: &Turned| only.is_none_or(|a| {
                let d = (t.angle - a).rem_euclid(TAU / 2.0);
                d.min(TAU / 2.0 - d) < 1e-6
            });
            let mut p = w.place(order, choice, &pair, Some(until))?;
            if at == 1 {
                p.iter_mut().flatten().for_each(|x| *x = quarter.then(*x).then(back));
            }
            let s = w.score(&p);
            Some((p, s))
        })
        .collect();
    found.into_iter().fold(best, better).0
}

/// The outline a part is nested by: its closed outlines, or, when it has open lines (a drawing for a pen, a single line), the convex
/// hull round all its points, so that it is placed too (a straight line gets a hair of width).
pub fn outline_of(part: &[Polyline]) -> Vec<Polyline> {
    if !part.is_empty() && part.iter().all(|p| p.closed && p.pts.len() >= 3) {
        return part.to_vec();
    }
    let pts: Vec<(f64, f64)> = part.iter().flat_map(|p| p.pts.iter().map(|q| (q.x, q.y))).collect();
    let hull = crate::hull::convex_hull(&pts);
    let ring = Polyline::new(hull.iter().map(|&(x, y)| Pt::new(x, y)).collect(), true);
    if hull.len() >= 3 && ring.area().abs() > 1e-6 {
        return vec![ring];
    }
    // A line (or a point): the hull has no inside; a thin box round it.
    let Some(b) = crate::design::box_of(part) else { return vec![] };
    let e = 0.05;
    vec![Polyline::new(vec![Pt::new(b.min.x - e, b.min.y - e), Pt::new(b.max.x + e, b.min.y - e), Pt::new(b.max.x + e, b.max.y + e), Pt::new(b.min.x - e, b.max.y + e)], true)]
}

/// As many of the parts as fit: nested the biggest first and the smallest first, the way that places more parts is kept (with as many,
/// the one that covers more). The outlines are taken by [`outline_of`]. With [`ANY_ANGLE`] more ways are tried when by quarter turns
/// not all of them fit.
pub fn nest_most(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Vec<Option<Xf>> {
    let outlines: Vec<Vec<Polyline>> = parts.iter().map(|p| outline_of(p)).collect();
    let walls: Vec<Vec<Polyline>> = obstacles.iter().map(|p| outline_of(p)).collect();
    most(&outlines, &walls, area, gap, turns)
}

/// Why the parts cannot be nested in an area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AreaError {
    /// The area is slanted (its corners are not square) or has no size.
    NotARectangle,
}

/// Nest as many `parts` as fit into the rectangle with the corners `corners` (in order round it, as a turned or mirrored rectangle
/// has them), around the `obstacles`, at least `gap` apart: the transform of each part (in the coordinates of the drawing), `None`
/// for a part that does not fit. The parts are only moved and turned, never mirrored; in a turned area they are laid out along its
/// sides.
pub fn nest_in_area(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], corners: [Pt; 4], gap: f64, turns: u32) -> Result<Vec<Option<Xf>>, AreaError> {
    let (u, v) = (Pt::new(corners[1].x - corners[0].x, corners[1].y - corners[0].y), Pt::new(corners[3].x - corners[0].x, corners[3].y - corners[0].y));
    let (lu, lv) = (u.x.hypot(u.y), v.x.hypot(v.y));
    if !(lu > 1e-6 && lv > 1e-6) || ((u.x * v.x + u.y * v.y) / (lu * lv)).abs() > 1e-3 {
        return Err(AreaError::NotARectangle);
    }
    // Into the frame of the area: turned so that its first side lies along x.
    let angle = u.y.atan2(u.x);
    let to_local = Xf::rotate(-angle);
    let back = Xf::rotate(angle);
    let local: Vec<Pt> = corners.iter().map(|c| to_local.apply(*c)).collect();
    let (mut min, mut max) = (local[0], local[0]);
    for p in &local {
        (min.x, min.y, max.x, max.y) = (min.x.min(p.x), min.y.min(p.y), max.x.max(p.x), max.y.max(p.y));
    }
    let moved = |set: &[Vec<Polyline>]| -> Vec<Vec<Polyline>> { set.iter().map(|part| part.iter().map(|p| p.transformed(&to_local)).collect()).collect() };
    let places = nest_most(&moved(parts), &moved(obstacles), Rect { min, max }, gap, turns);
    Ok(places.into_iter().map(|x| x.map(|x| to_local.then(x).then(back))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Polyline {
        Polyline::new(vec![Pt::new(x, y), Pt::new(x + w, y), Pt::new(x + w, y + h), Pt::new(x, y + h)], true)
    }

    fn moved(part: &[Polyline], xf: &Xf) -> Vec<Polyline> {
        part.iter().map(|p| Polyline::new(p.pts.iter().map(|q| xf.apply(*q)).collect(), true)).collect()
    }

    fn sheet(w: f64, h: f64) -> Rect {
        Rect { min: Pt::new(0.0, 0.0), max: Pt::new(w, h) }
    }

    /// No two placed parts overlap or come closer than `gap` (with a little for the flattening), and all are on the sheet.
    fn check(parts: &[Vec<Polyline>], places: &[Option<Xf>], area: Rect, gap: f64) {
        let placed: Vec<Vec<Polyline>> = parts.iter().zip(places).filter_map(|(p, x)| x.as_ref().map(|x| moved(p, x))).collect();
        for p in &placed {
            let b = crate::design::box_of(p).unwrap();
            assert!(b.min.x >= area.min.x - 1e-6 && b.min.y >= area.min.y - 1e-6 && b.max.x <= area.max.x + 1e-6 && b.max.y <= area.max.y + 1e-6, "{b:?}");
        }
        for i in 0..placed.len() {
            for j in i + 1..placed.len() {
                let a = ops::offset(&placed[i], gap / 2.0 - 0.05);
                let b = ops::offset(&placed[j], gap / 2.0 - 0.05);
                let both = ops::boolean(&a, &b, ops::BoolOp::Intersect);
                let area: f64 = both.iter().map(|p| p.area().abs()).sum();
                assert!(area < 1e-3, "parts {i} and {j} overlap by {area}");
            }
        }
    }

    #[test]
    fn rectangles_fill_the_sheet_without_touching() {
        let parts: Vec<Vec<Polyline>> = (0..6).map(|i| vec![rect(i as f64 * 50.0, 300.0, 40.0, 30.0)]).collect();
        let area = sheet(100.0, 100.0);
        let places = nest(&parts, area, 2.0, 1);
        assert!(places.iter().all(Option::is_some), "six 40 x 30 fit on 100 x 100 two by three");
        check(&parts, &places, area, 2.0);
        // Too many: the rest is left where it is.
        let more: Vec<Vec<Polyline>> = (0..12).map(|i| vec![rect(i as f64 * 50.0, 300.0, 40.0, 30.0)]).collect();
        let places = nest(&more, area, 2.0, 1);
        let n = places.iter().filter(|p| p.is_some()).count();
        assert!((6..12).contains(&n), "{n}");
        check(&more, &places, area, 2.0);
    }

    #[test]
    fn a_small_part_goes_into_the_hole_of_a_big_one() {
        // A frame 60 x 60 with a 40 x 40 hole, and a 20 x 20 square: the sheet is only 64 high, so the square must go in the hole.
        let mut hole = rect(10.0, 10.0, 40.0, 40.0);
        hole.pts.reverse();
        let parts = vec![vec![rect(0.0, 0.0, 60.0, 60.0), hole], vec![rect(200.0, 200.0, 20.0, 20.0)]];
        let area = sheet(64.0, 64.0);
        let places = nest(&parts, area, 2.0, 1);
        assert!(places.iter().all(Option::is_some), "{places:?}");
        check(&parts, &places, area, 2.0);
    }

    #[test]
    fn turning_lets_long_parts_fit_and_ls_lock_into_each_other() {
        // 80 x 10 bars on a 30 x 90 sheet: only turned by a quarter.
        let bars: Vec<Vec<Polyline>> = (0..2).map(|i| vec![rect(0.0, i as f64 * 20.0, 80.0, 10.0)]).collect();
        let area = sheet(30.0, 90.0);
        assert!(nest(&bars, area, 1.0, 1).iter().all(Option::is_none));
        let places = nest(&bars, area, 1.0, 4);
        assert!(places.iter().all(Option::is_some));
        check(&bars, &places, area, 1.0);
        // Two L shapes of 40 x 40 (arms 15 wide) fit on 59 x 59 only one in the corner of the other (turned half a turn).
        let l = |x: f64| vec![Polyline::new(vec![Pt::new(x, 0.0), Pt::new(x + 40.0, 0.0), Pt::new(x + 40.0, 15.0), Pt::new(x + 15.0, 15.0), Pt::new(x + 15.0, 40.0), Pt::new(x, 40.0)], true)];
        let ls = vec![l(0.0), l(100.0)];
        let area = sheet(59.0, 59.0);
        let places = nest(&ls, area, 1.0, 2);
        assert!(places.iter().all(Option::is_some), "{places:?}");
        check(&ls, &places, area, 1.0);
        let boxes = super::super::design::nest_boxes(&[(40.0, 40.0), (40.0, 40.0)], (59.0, 59.0), 1.0, true);
        assert!(boxes.is_none(), "by their boxes they do not fit");
    }

    #[test]
    fn the_most_parts_win_over_the_biggest_first() {
        // A 100 x 30 bar and five 20 x 20 squares on 120 x 40: the bar first leaves no room for a square, the squares first fit all five.
        let mut parts = vec![vec![rect(0.0, 100.0, 100.0, 30.0)]];
        parts.extend((0..5).map(|i| vec![rect(i as f64 * 30.0, 200.0, 20.0, 20.0)]));
        let area = sheet(120.0, 40.0);
        assert_eq!(nest_ordered(&parts, &[], area, 2.0, 1, Order::BiggestFirst).iter().filter(|p| p.is_some()).count(), 1);
        let places = nest_most(&parts, &[], area, 2.0, 1);
        assert_eq!(places.iter().filter(|p| p.is_some()).count(), 5, "{places:?}");
        assert!(places[0].is_none(), "the bar is the one left out");
        check(&parts, &places, area, 2.0);
    }

    #[test]
    fn parts_keep_away_from_what_is_already_in_the_area() {
        // A 20 x 20 square already stands at the left of a 50 x 20 area: two 12 x 12 squares go to its right, not over it.
        let wall = vec![rect(0.0, 0.0, 20.0, 20.0)];
        let parts: Vec<Vec<Polyline>> = (0..2).map(|i| vec![rect(100.0 + i as f64 * 20.0, 100.0, 12.0, 12.0)]).collect();
        let area = sheet(50.0, 20.0);
        let places = nest_most(&parts, std::slice::from_ref(&wall), area, 1.0, 1);
        let placed: Vec<Vec<Polyline>> = parts.iter().zip(&places).filter_map(|(p, x)| x.as_ref().map(|x| moved(p, x))).collect();
        assert!(!placed.is_empty());
        for p in &placed {
            assert!(crate::design::box_of(p).unwrap().min.x >= 20.0 + 1.0 - 0.05, "{p:?}");
        }
        let mut all = placed.clone();
        all.push(wall);
        let ids: Vec<Option<Xf>> = vec![Some(Xf::IDENTITY); all.len()];
        check(&all, &ids, area, 1.0);
    }

    #[test]
    fn open_lines_are_nested_by_the_band_round_them() {
        // A zigzag (open) and a single straight line: both are placed, inside the area.
        let zig = vec![Polyline::new(vec![Pt::new(200.0, 0.0), Pt::new(210.0, 10.0), Pt::new(220.0, 0.0), Pt::new(230.0, 10.0)], false)];
        let line = vec![Polyline::new(vec![Pt::new(300.0, 0.0), Pt::new(330.0, 0.0)], false)];
        assert!(nest(&[zig.clone()], sheet(50.0, 50.0), 1.0, 1)[0].is_none(), "the plain nest leaves open lines out");
        let area = sheet(50.0, 50.0);
        let places = nest_most(&[zig.clone(), line.clone()], &[], area, 1.0, 1);
        assert!(places.iter().all(Option::is_some), "{places:?}");
        for (p, x) in [zig, line].iter().zip(&places) {
            let b = crate::design::box_of(&moved(p, x.as_ref().unwrap())).unwrap();
            assert!(b.min.x >= -1e-6 && b.min.y >= -1e-6 && b.max.x <= 50.0 + 1e-6 && b.max.y <= 50.0 + 1e-6, "{b:?}");
        }
    }

    #[test]
    fn a_turned_area_is_filled_along_its_sides() {
        // A 60 x 40 area turned by 30 degrees about (100, 50); four 15 x 15 squares from far away.
        let turn = Xf::rotate_about(30f64.to_radians(), Pt::new(100.0, 50.0));
        let corners = [Pt::new(100.0, 50.0), Pt::new(160.0, 50.0), Pt::new(160.0, 90.0), Pt::new(100.0, 90.0)].map(|c| turn.apply(c));
        let parts: Vec<Vec<Polyline>> = (0..4).map(|i| vec![rect(500.0 + i as f64 * 30.0, 500.0, 15.0, 15.0)]).collect();
        let places = nest_in_area(&parts, &[], corners, 2.0, 4).unwrap();
        assert!(places.iter().all(Option::is_some), "{places:?}");
        // Back in the frame of the area every part lies inside 60 x 40, and none overlaps another.
        let back = turn.inverse().unwrap();
        let local: Vec<Vec<Polyline>> = parts.iter().zip(&places).map(|(p, x)| moved(&moved(p, x.as_ref().unwrap()), &back)).collect();
        let area = Rect { min: Pt::new(100.0, 50.0), max: Pt::new(160.0, 90.0) };
        let ids: Vec<Option<Xf>> = vec![Some(Xf::IDENTITY); local.len()];
        check(&local, &ids, area, 2.0);
        // Moved and turned only: the squares keep their size and are not mirrored.
        for (p, x) in parts.iter().zip(&places) {
            let x = x.as_ref().unwrap();
            assert!((x.det() - 1.0).abs() < 1e-9, "{x:?}");
            assert!((moved(p, x)[0].area().abs() - 225.0).abs() < 1e-6);
        }
        // A slanted area is refused.
        let slant = [Pt::new(0.0, 0.0), Pt::new(60.0, 0.0), Pt::new(80.0, 40.0), Pt::new(20.0, 40.0)];
        assert_eq!(nest_in_area(&parts, &[], slant, 2.0, 4), Err(AreaError::NotARectangle));
    }

    /// How many are placed by quarter turns and by any angle; the latter is checked for gaps.
    fn by_any(parts: &[Vec<Polyline>], area: Rect, gap: f64) -> (usize, usize) {
        let n = |p: &[Option<Xf>]| p.iter().filter(|p| p.is_some()).count();
        let t = Instant::now();
        let any = nest_most(parts, &[], area, gap, ANY_ANGLE);
        check(parts, &any, area, gap);
        for x in any.iter().flatten() {
            assert!((x.det() - 1.0).abs() < 1e-9, "turned and moved only: {x:?}");
        }
        let r = (n(&nest_most(parts, &[], area, gap, 4)), n(&any));
        println!("{r:?} of {} in {:?}", parts.len(), t.elapsed());
        r
    }

    #[test]
    fn any_angle_places_more_than_quarter_turns() {
        // A bar longer than both sides of the sheet lies along the diagonal.
        let bar = vec![vec![rect(300.0, 0.0, 120.0, 8.0)]];
        assert_eq!(by_any(&bar, sheet(110.0, 80.0), 1.0), (0, 1));
        // Slanted bars (parallelograms lying askew in the drawing) go side by side when they are laid straight.
        let askew = Xf::rotate(33f64.to_radians());
        let bars: Vec<Vec<Polyline>> = (0..12).map(|i| vec![rect(i as f64 * 70.0, 300.0, 60.0, 12.0).transformed(&askew)]).collect();
        let (quarter, any) = by_any(&bars, sheet(130.0, 80.0), 2.0);
        assert!(any == 10 && quarter < any, "{quarter} {any}");
        // What fits by quarter turns is not turned askew.
        let squares: Vec<Vec<Polyline>> = (0..4).map(|i| vec![rect(i as f64 * 50.0, 300.0, 40.0, 40.0)]).collect();
        for x in nest_most(&squares, &[], sheet(90.0, 90.0), 2.0, ANY_ANGLE) {
            let x = x.unwrap();
            assert!(x.b.abs() < 1e-9 || x.a.abs() < 1e-9, "{x:?}");
        }
    }

    #[test]
    fn any_angle_is_never_worse_and_takes_a_moment() {
        let shape = |pts: &[(f64, f64)], at: f64| vec![Polyline::new(pts.iter().map(|p| Pt::new(p.0 + at, p.1 + 400.0)).collect(), true)];
        let many = |pts: &[(f64, f64)], n: usize| -> Vec<Vec<Polyline>> { (0..n).map(|i| shape(pts, i as f64 * 100.0)).collect() };
        let triangle = [(0.0, 0.0), (40.0, 0.0), (20.0, 34.6)];
        let ell = [(0.0, 0.0), (40.0, 0.0), (40.0, 12.0), (12.0, 12.0), (12.0, 40.0), (0.0, 40.0)];
        let kite = [(0.0, 0.0), (50.0, 18.0), (60.0, 60.0), (18.0, 50.0)];
        for (name, parts) in [("triangles", many(&triangle, 80)), ("L", many(&ell, 80)), ("kites", many(&kite, 60))] {
            print!("{name}: ");
            let (quarter, any) = by_any(&parts, sheet(300.0, 200.0), 2.0);
            assert!(any >= quarter, "{name}: {quarter} {any}");
        }
        // Many different ones.
        let mixed: Vec<Vec<Polyline>> = (0..120)
            .map(|i| {
                let n = 3 + i % 6;
                let r = 8.0 + (i * 7 % 23) as f64;
                let pts: Vec<(f64, f64)> = (0..n).map(|k| TAU * k as f64 / n as f64 + i as f64).map(|a| (r * a.cos(), r * 0.6 * a.sin())).collect();
                shape(&pts, i as f64 * 100.0)
            })
            .collect();
        print!("mixed: ");
        let (quarter, any) = by_any(&mixed, sheet(300.0, 200.0), 2.0);
        assert!(any >= quarter, "{quarter} {any}");
    }
}

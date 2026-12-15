//! Nesting by the real outlines of the parts (true shape): the sheet is a grid of small cells, every part (grown by half the gap,
//! and a little more so that the grid never lets two parts touch) is a mask of the cells it covers, holes left open, and the parts
//! are put one after the other, the biggest first, at the first place from the top left where they fit, turned the way that
//! fits highest. A small part can so go into the hole of a big one, and an L into the corner of another.
use crate::geom::{Polyline, Pt, Rect, Xf};
use crate::ops;

/// Cells of the sheet at most (the size of a cell follows from it, never finer than 0.25 mm).
const MAX_CELLS: f64 = 400_000.0;

/// The cells a part covers, row by row: for every row from the top the runs `[from, to)` of covered cells.
struct Mask {
    rows: Vec<Vec<(usize, usize)>>,
    width: usize,
    /// The corner of the grown outline (where the cell 0, 0 begins) in the part's turned coordinates.
    corner: Pt,
}

/// The covered runs of one row between the heights `y0` and `y1` (even-odd over all the rings): the union of the runs at the top,
/// the middle and the bottom of the row.
fn row_runs(rings: &[Polyline], y0: f64, y1: f64, x0: f64, cell: f64, width: usize) -> Vec<(usize, usize)> {
    let mut spans: Vec<(f64, f64)> = vec![];
    for y in [y0 + 1e-7, (y0 + y1) / 2.0, y1 - 1e-7] {
        let mut xs: Vec<f64> = vec![];
        for r in rings {
            let n = r.pts.len();
            for i in 0..n {
                let (a, b) = (r.pts[i], r.pts[(i + 1) % n]);
                if (a.y > y) != (b.y > y) {
                    xs.push(a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        for p in xs.chunks(2) {
            if let [a, b] = p {
                spans.push((*a, *b));
            }
        }
    }
    let mut cells: Vec<(usize, usize)> = spans
        .into_iter()
        .map(|(a, b)| (((a - x0) / cell).floor().max(0.0) as usize, (((b - x0) / cell).ceil().max(0.0) as usize).min(width)))
        .filter(|(a, b)| b > a)
        .collect();
    cells.sort();
    let mut out: Vec<(usize, usize)> = vec![];
    for (a, b) in cells {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn mask_of(polys: &[Polyline], grow: f64, cell: f64) -> Option<Mask> {
    let grown = ops::offset(polys, grow);
    let b = crate::design::box_of(&grown)?;
    let width = ((b.max.x - b.min.x) / cell).ceil().max(1.0) as usize;
    let height = ((b.max.y - b.min.y) / cell).ceil().max(1.0) as usize;
    let rows = (0..height).map(|j| row_runs(&grown, b.min.y + j as f64 * cell, b.min.y + (j + 1) as f64 * cell, b.min.x, cell, width)).collect();
    Some(Mask { rows, width, corner: b.min })
}

/// The sheet: which cells are taken, and for every cell how many free cells start there in its row.
struct Sheet {
    w: usize,
    h: usize,
    taken: Vec<Vec<bool>>,
    free: Vec<Vec<u32>>,
}

impl Sheet {
    fn new(w: usize, h: usize) -> Sheet {
        let mut s = Sheet { w, h, taken: vec![vec![false; w]; h], free: vec![vec![0; w + 1]; h] };
        for y in 0..h {
            s.recount(y);
        }
        s
    }
    fn recount(&mut self, y: usize) {
        let mut run = 0u32;
        for x in (0..self.w).rev() {
            run = if self.taken[y][x] { 0 } else { run + 1 };
            self.free[y][x] = run;
        }
    }
    fn fits(&self, m: &Mask, cx: usize, cy: usize) -> bool {
        if cx + m.width > self.w || cy + m.rows.len() > self.h {
            return false;
        }
        m.rows.iter().enumerate().all(|(r, runs)| runs.iter().all(|&(a, b)| self.free[cy + r][cx + a] as usize >= b - a))
    }
    /// The first place from the top left, rows first, no lower than `limit`.
    fn first_fit(&self, m: &Mask, limit: usize) -> Option<(usize, usize)> {
        if m.width > self.w || m.rows.len() > self.h {
            return None;
        }
        (0..=(self.h - m.rows.len()).min(limit)).find_map(|cy| (0..=self.w - m.width).find(|&cx| self.fits(m, cx, cy)).map(|cx| (cx, cy)))
    }
    fn take(&mut self, m: &Mask, cx: usize, cy: usize) {
        self.block(m, cx as isize, cy as isize);
    }
    /// Take the cells of `m` put with its first cell at (`cx`, `cy`), which may lie off the sheet: only what is on it is taken.
    fn block(&mut self, m: &Mask, cx: isize, cy: isize) {
        for (r, runs) in m.rows.iter().enumerate() {
            let y = cy + r as isize;
            if y < 0 || y >= self.h as isize {
                continue;
            }
            let y = y as usize;
            for &(a, b) in runs {
                let (from, to) = ((cx + a as isize).max(0), (cx + b as isize).min(self.w as isize));
                for x in from..to.max(from) {
                    self.taken[y][x as usize] = true;
                }
            }
            self.recount(y);
        }
    }
}

/// Where every part goes on the sheet `area`, at least `gap` apart, turned in `turns` equal steps of a full turn (1 = not
/// turned, 2 = also upside down, 4 = by quarters, 8 = by eighths): the transform to apply to the part, or `None` for a part that does
/// not fit (any more). The parts are in the coordinates of the sheet as they are now.
pub fn nest(parts: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Vec<Option<Xf>> {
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

/// Nest as [`nest`], around `obstacles` (outlines already on the sheet, in its coordinates, which no part may come nearer than `gap`),
/// the parts in the `order` given.
pub fn nest_ordered(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32, order: Order) -> Vec<Option<Xf>> {
    let (aw, ah) = (area.max.x - area.min.x, area.max.y - area.min.y);
    let mut out = vec![None; parts.len()];
    if !(aw > 0.0 && ah > 0.0) {
        return out;
    }
    let cell = (aw * ah / MAX_CELLS).sqrt().max(0.25);
    let mut sheet = Sheet::new((aw / cell).floor() as usize, (ah / cell).floor() as usize);
    // Grown by half the gap on each part, and by most of a cell so that what the grid misses is never closer than the gap.
    let grow = gap.max(0.0) / 2.0 + cell * 0.75;
    for o in obstacles {
        let polys: Vec<Polyline> = o.iter().filter(|p| p.closed && p.pts.len() >= 3).cloned().collect();
        if let Some(m) = mask_of(&polys, grow, cell) {
            let (cx, cy) = (((m.corner.x - area.min.x) / cell).floor() as isize, ((m.corner.y - area.min.y) / cell).floor() as isize);
            // One cell more on every side: the mask of the obstacle does not start on a line of the grid.
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                sheet.block(&m, cx + dx, cy + dy);
            }
        }
    }
    let turns = turns.clamp(1, 36);
    let mut order_of: Vec<usize> = (0..parts.len()).collect();
    let size = |i: usize| crate::design::box_of(&parts[i]).map_or(0.0, |b| (b.max.x - b.min.x) * (b.max.y - b.min.y));
    match order {
        Order::BiggestFirst => order_of.sort_by(|&a, &b| size(b).total_cmp(&size(a))),
        Order::SmallestFirst => order_of.sort_by(|&a, &b| size(a).total_cmp(&size(b))),
    }
    for i in order_of {
        let polys: Vec<Polyline> = parts[i].iter().filter(|p| p.closed && p.pts.len() >= 3).cloned().collect();
        let Some(centre) = crate::design::box_of(&polys).map(|b| b.center()) else { continue };
        let mut best: Option<(usize, usize, Xf, Mask)> = None;
        for k in 0..turns {
            let turn = Xf::rotate_about(std::f64::consts::TAU * k as f64 / turns as f64, centre);
            let turned: Vec<Polyline> = polys.iter().map(|p| Polyline::new(p.pts.iter().map(|q| turn.apply(*q)).collect(), true)).collect();
            let Some(m) = mask_of(&turned, grow, cell) else { continue };
            let limit = best.as_ref().map_or(usize::MAX, |b| b.1);
            if let Some((cx, cy)) = sheet.first_fit(&m, limit) {
                if best.as_ref().is_none_or(|b| (cy, cx) < (b.1, b.0)) {
                    best = Some((cx, cy, turn, m));
                }
            }
        }
        if let Some((cx, cy, turn, m)) = best {
            sheet.take(&m, cx, cy);
            let to = Pt::new(area.min.x + cx as f64 * cell, area.min.y + cy as f64 * cell);
            out[i] = Some(turn.then(Xf::translate(to.x - m.corner.x, to.y - m.corner.y)));
        }
    }
    out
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
/// the one that covers more). The outlines are taken by [`outline_of`].
pub fn nest_most(parts: &[Vec<Polyline>], obstacles: &[Vec<Polyline>], area: Rect, gap: f64, turns: u32) -> Vec<Option<Xf>> {
    let outlines: Vec<Vec<Polyline>> = parts.iter().map(|p| outline_of(p)).collect();
    let walls: Vec<Vec<Polyline>> = obstacles.iter().map(|p| outline_of(p)).collect();
    let size = |i: usize| crate::design::box_of(&outlines[i]).map_or(0.0, |b| (b.max.x - b.min.x) * (b.max.y - b.min.y));
    let score = |places: &[Option<Xf>]| (places.iter().filter(|p| p.is_some()).count(), places.iter().enumerate().filter(|(_, p)| p.is_some()).map(|(i, _)| size(i)).sum::<f64>());
    let big = nest_ordered(&outlines, &walls, area, gap, turns, Order::BiggestFirst);
    let small = nest_ordered(&outlines, &walls, area, gap, turns, Order::SmallestFirst);
    let (a, b) = (score(&big), score(&small));
    if b.0 > a.0 || (b.0 == a.0 && b.1 > a.1 + 1e-9) {
        small
    } else {
        big
    }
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

}

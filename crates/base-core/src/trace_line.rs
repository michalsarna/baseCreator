//! The line of a traced outline: put between the pixels where the greys say the edge is, its corners made sharp again, the ripples taken
//! out, and smooth curves laid along it.
use crate::bezier::{Contour, Node};
use crate::geom::Pt;
use crate::image::ImageData;

fn add(a: Pt, b: Pt, k: f64) -> Pt {
    Pt::new(a.x + b.x * k, a.y + b.y * k)
}

fn sub(a: Pt, b: Pt) -> Pt {
    Pt::new(a.x - b.x, a.y - b.y)
}

fn dot(a: Pt, b: Pt) -> f64 {
    a.x * b.x + a.y * b.y
}

fn unit(a: Pt) -> Pt {
    let l = a.x.hypot(a.y);
    if l < 1e-12 { Pt::new(0.0, 0.0) } else { Pt::new(a.x / l, a.y / l) }
}

/// The threshold halfway between the background and the shapes: the two groups of greys that lie the furthest apart (Otsu), and the middle
/// between them. 128 for a picture of one grey.
pub fn auto_threshold(im: &ImageData) -> u8 {
    let hist = im.histogram();
    let (count, sum) = hist.iter().enumerate().fold((0.0, 0.0), |(n, s), (g, h)| (n + *h as f64, s + g as f64 * *h as f64));
    let (mut n, mut s, mut best) = (0.0, 0.0, (0.0, 128.0));
    for (g, h) in hist.iter().enumerate() {
        n += *h as f64;
        s += g as f64 * *h as f64;
        if n > 0.0 && n < count {
            let (dark, light) = (s / n, (sum - s) / (count - n));
            let apart = n * (count - n) * (light - dark) * (light - dark);
            if apart > best.0 {
                best = (apart, (dark + light) / 2.0);
            }
        }
    }
    (best.1 + 0.5).clamp(1.0, 254.0) as u8
}

/// The picture with at most `max` pixels along its longer side, each the mean of those it stands for, so that the greys of the edges stay.
pub fn shrunk(im: &ImageData, max: u32) -> ImageData {
    let longest = im.px_w.max(im.px_h);
    if longest <= max {
        return im.clone();
    }
    let k = max as f64 / longest as f64;
    let (w, h) = (((im.px_w as f64 * k).round() as usize).max(1), ((im.px_h as f64 * k).round() as usize).max(1));
    let (pw, ph) = (im.px_w as usize, im.px_h as usize);
    let part = |i: usize, n: usize, all: usize| (i * all / n, ((i + 1) * all / n).max(i * all / n + 1).min(all));
    use rayon::prelude::*;
    let mut gray = vec![0u8; w * h];
    gray.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
        let (y0, y1) = part(y, h, ph);
        for (x, g) in row.iter_mut().enumerate() {
            let (x0, x1) = part(x, w, pw);
            let sum: u32 = (y0..y1).map(|j| im.gray[j * pw + x0..j * pw + x1].iter().map(|v| *v as u32).sum::<u32>()).sum();
            let n = ((y1 - y0) * (x1 - x0)) as u32;
            *g = ((sum + n / 2) / n) as u8;
        }
    });
    ImageData { name: im.name.clone(), px_w: w as u32, px_h: h as u32, gray, w: im.w, h: im.h, invert: im.invert }
}

/// The steps of an outline along the sides of the pixels moved to where the edge is: `level` is above 0 in what is traced and 0 or below
/// beside it (`None` outside the picture), and the edge is where it would be 0 between two pixels.
pub(crate) fn between_pixels(steps: &[(i32, i32)], level: impl Fn(i32, i32) -> Option<f64>) -> Vec<Pt> {
    let n = steps.len();
    (0..n)
        .map(|i| {
            let (a, b) = (steps[i], steps[(i + 1) % n]);
            // The pixel that is traced lies on the right-hand side of the step.
            let (inside, beside) = match (b.0 - a.0, b.1 - a.1) {
                (1, _) => ((a.0, a.1), (a.0, a.1 - 1)),
                (-1, _) => ((b.0, b.1 - 1), (b.0, b.1)),
                (_, 1) => ((a.0 - 1, a.1), (a.0, a.1)),
                _ => ((b.0, b.1), (b.0 - 1, b.1)),
            };
            let f = match (level(inside.0, inside.1), level(beside.0, beside.1)) {
                (Some(u), Some(v)) if u > v => (u / (u - v)).clamp(0.0, 1.0),
                _ => 0.5,
            };
            Pt::new(inside.0 as f64 + 0.5 + f * (beside.0 - inside.0) as f64, inside.1 as f64 + 0.5 + f * (beside.1 - inside.1) as f64)
        })
        .collect()
}

/// How far (points) the turn at a corner is measured: along long sides, and at the end of a thin line, where the next corner is near.
const REACH: usize = 6;
const NEAR: usize = 3;
/// The furthest (pixels) a corner is put from where the pixels show it.
const SHARPER: f64 = 1.0;

/// The corners of a closed line, each put where its two sides meet (the pixels cut it off): their places in the line, in order.
pub(crate) fn sharpen(p: &mut [Pt]) -> Vec<usize> {
    let n = p.len();
    let turn = |i: usize, k: usize| {
        let (u, v) = (sub(p[i], p[(i + n - k) % n]), sub(p[(i + k) % n], p[i]));
        (u.x * v.y - u.y * v.x).atan2(dot(u, v)).abs()
    };
    // Where the line turns the most within `k` points, all at once: along a small circle half the way has half the turn.
    let find = |k: usize, least: f64, all_at_once: f64| -> Vec<usize> {
        let turns: Vec<f64> = (0..n).map(|i| turn(i, k)).collect();
        let most = |i: usize| (1..k).all(|j| turns[i] > turns[(i + n - j) % n] - 1e-9 && turns[i] > turns[(i + j) % n] + 1e-9);
        (0..n).filter(|&i| turns[i] > least && most(i) && turn(i, k.div_ceil(2)) > all_at_once * turns[i]).collect()
    };
    let k = REACH.min(n / 8);
    if k < 2 {
        return vec![];
    }
    // A corner seen from near must be one from further off too: a grain at the edge is not.
    let mut found: Vec<(usize, usize)> = if k > NEAR { find(NEAR, 0.9, 0.5).into_iter().filter(|i| turn(*i, k) > 0.9).map(|i| (i, NEAR)).collect() } else { vec![] };
    for i in find(k, 0.95, 0.75) {
        let beside = |j: usize| i.abs_diff(j).min(n - i.abs_diff(j)) <= NEAR;
        match found.iter().filter(|(j, _)| beside(*j)).count() {
            0 => found.push((i, k)),
            // One corner seen from near and from further off: its long sides say best where it is.
            1 => {
                found.retain(|(j, _)| !beside(*j));
                found.push((i, k));
            }
            _ => {}
        }
    }
    found.sort_unstable();
    let meet: Vec<Pt> = found
        .iter()
        .map(|&(i, k)| {
            let near = (k / 3).max(1);
            let (a, b) = (p[(i + n - k) % n], p[(i + n - near) % n]);
            let (c, d) = (p[(i + near) % n], p[(i + k) % n]);
            let (u, v) = (sub(b, a), sub(c, d));
            let det = u.x * v.y - u.y * v.x;
            if det.abs() < 1e-6 {
                return p[i];
            }
            let w = sub(c, a);
            let way = sub(add(a, u, (w.x * v.y - w.y * v.x) / det), p[i]);
            add(p[i], way, (SHARPER / way.x.hypot(way.y).max(1e-9)).min(1.0))
        })
        .collect();
    for ((i, _), q) in found.iter().zip(meet) {
        p[*i] = q;
    }
    found.into_iter().map(|(i, _)| i).collect()
}

/// A piece of a line, or a closed one (`ends` false), with its ripples shorter than about `width` points taken out. What is longer keeps its
/// place: what one round takes off a bend, the second gives back.
fn calm(p: &[Pt], width: f64, ends: bool) -> Vec<Pt> {
    let n = p.len();
    // A short piece is smoothed less, so that a small dot stays as big as it is.
    let width = width.min(n as f64 / if ends { 6.0 } else { 16.0 });
    if width < 0.2 || n < 5 {
        return p.to_vec();
    }
    let reach = ((width * 3.0).ceil() as usize).min(n - 1);
    let mut weight: Vec<f64> = (0..=reach).map(|i| (-0.5 * (i as f64 / width).powi(2)).exp()).collect();
    let all = weight[0] + 2.0 * weight[1..].iter().sum::<f64>();
    weight.iter_mut().for_each(|w| *w /= all);
    let round = |p: &[Pt]| -> Vec<Pt> {
        // Beyond its ends a piece goes on turned about them, so the ends stay where they are.
        let at = |i: isize| {
            let last = n as isize - 1;
            match (ends, i) {
                (false, _) => p[i.rem_euclid(n as isize) as usize],
                (true, i) if i < 0 => add(add(p[0], p[0], 1.0), p[(-i) as usize], -1.0),
                (true, i) if i > last => add(add(p[n - 1], p[n - 1], 1.0), p[(2 * last - i) as usize], -1.0),
                (true, i) => p[i as usize],
            }
        };
        (0..n as isize)
            .map(|i| {
                let mut q = Pt::new(p[i as usize].x * weight[0], p[i as usize].y * weight[0]);
                for (j, w) in weight.iter().enumerate().skip(1) {
                    let (a, b) = (at(i - j as isize), at(i + j as isize));
                    q = Pt::new(q.x + (a.x + b.x) * w, q.y + (a.y + b.y) * w);
                }
                q
            })
            .collect()
    };
    let once = round(p);
    let twice = round(&once);
    once.iter().zip(&twice).map(|(a, b)| Pt::new(2.0 * a.x - b.x, 2.0 * a.y - b.y)).collect()
}

/// The line cut at its corners: every piece with both its ends, or the whole line when it has none.
pub(crate) fn pieces(p: &[Pt], corners: &[usize], width: f64) -> Vec<Vec<Pt>> {
    let n = p.len();
    if corners.is_empty() {
        return vec![calm(p, width, false)];
    }
    (0..corners.len())
        .map(|c| {
            let (from, to) = (corners[c], corners[(c + 1) % corners.len()]);
            let long = if to > from { to - from } else { to + n - from };
            let piece: Vec<Pt> = (0..=long).map(|i| p[(from + i) % n]).collect();
            calm(&piece, width, true)
        })
        .collect()
}

fn cubic(b: &[Pt; 4], t: f64) -> Pt {
    let s = 1.0 - t;
    let k = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    Pt::new((0..4).map(|i| b[i].x * k[i]).sum(), (0..4).map(|i| b[i].y * k[i]).sum())
}

/// The cubic from the first to the last point with the directions `a` and `b` at its ends that lies closest to `p`, taken at `at`.
fn closest(p: &[Pt], at: &[f64], a: Pt, b: Pt) -> [Pt; 4] {
    let (first, last) = (p[0], p[p.len() - 1]);
    let (mut aa, mut ab, mut bb, mut xa, mut xb) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (q, &t) in p.iter().zip(at) {
        let s = 1.0 - t;
        let (k1, k2) = (3.0 * s * s * t, 3.0 * s * t * t);
        let (u, v) = (Pt::new(a.x * k1, a.y * k1), Pt::new(b.x * k2, b.y * k2));
        let rest = add(add(*q, first, -(s * s * s + k1)), last, -(t * t * t + k2));
        aa += dot(u, u);
        ab += dot(u, v);
        bb += dot(v, v);
        xa += dot(u, rest);
        xb += dot(v, rest);
    }
    let (det, chord) = (aa * bb - ab * ab, first.dist(last));
    let (mut l, mut r) = if det.abs() > 1e-12 { ((xa * bb - xb * ab) / det, (aa * xb - ab * xa) / det) } else { (0.0, 0.0) };
    if !(l > chord * 0.01 && r > chord * 0.01 && l < chord * 4.0 && r < chord * 4.0) {
        (l, r) = (chord / 3.0, chord / 3.0);
    }
    [first, add(first, a, l), add(last, b, r), last]
}

/// Curves along `p`, none further from its points than `tol`; `a` and `b` are the directions into the line at its two ends.
fn lay(p: &[Pt], a: Pt, b: Pt, tol: f64, out: &mut Vec<[Pt; 4]>) {
    let n = p.len();
    if n < 3 {
        let l = p[0].dist(p[n - 1]) / 3.0;
        out.push([p[0], add(p[0], a, l), add(p[n - 1], b, l), p[n - 1]]);
        return;
    }
    let mut at = vec![0.0; n];
    for i in 1..n {
        at[i] = at[i - 1] + p[i].dist(p[i - 1]);
    }
    let all = at[n - 1].max(1e-12);
    at.iter_mut().for_each(|t| *t /= all);
    let mut worst = (0.0, n / 2);
    for round in 0..4 {
        let c = closest(p, &at, a, b);
        worst = (1..n - 1).map(|i| (cubic(&c, at[i]).dist(p[i]), i)).fold((0.0, n / 2), |m, v| if v.0 > m.0 { v } else { m });
        if worst.0 <= tol {
            out.push(c);
            return;
        }
        if worst.0 > tol * 5.0 || round == 3 {
            break;
        }
        // Each point to the nearest place on the curve (one step of Newton).
        let d1 = [0, 1, 2].map(|i| Pt::new(3.0 * (c[i + 1].x - c[i].x), 3.0 * (c[i + 1].y - c[i].y)));
        let d2 = [0, 1].map(|i| Pt::new(2.0 * (d1[i + 1].x - d1[i].x), 2.0 * (d1[i + 1].y - d1[i].y)));
        for i in 1..n - 1 {
            let t = at[i];
            let s = 1.0 - t;
            let e = sub(cubic(&c, t), p[i]);
            let v = add(add(Pt::new(d1[0].x * s * s, d1[0].y * s * s), d1[1], 2.0 * s * t), d1[2], t * t);
            let w = add(Pt::new(d2[0].x * s, d2[0].y * s), d2[1], t);
            let slope = dot(v, v) + dot(e, w);
            if slope.abs() > 1e-12 {
                at[i] = (t - dot(e, v) / slope).clamp(0.0, 1.0);
            }
        }
    }
    let i = worst.1.clamp(1, n - 2);
    let (lo, hi) = (i.saturating_sub(3), (i + 3).min(n - 1));
    let way = unit(sub(p[lo], p[hi]));
    lay(&p[..=i], a, way, tol, out);
    lay(&p[i..], Pt::new(-way.x, -way.y), b, tol, out);
}

/// The pieces of a closed line as an outline of smooth curves within `tol` of them; straight between two corners where the line is.
pub(crate) fn curves(pieces: &[Vec<Pt>], closed: bool, tol: f64) -> Contour {
    let mut nodes: Vec<Node> = vec![];
    for p in pieces {
        let n = p.len();
        let first = nodes.len();
        if closed {
            // One line without corners: round to its start, in the direction it leaves it.
            let mut p = p.clone();
            p.push(p[0]);
            let way = unit(sub(p[2.min(n - 1)], p[n - 2.min(n - 1)]));
            let mut cs = vec![];
            lay(&p, way, Pt::new(-way.x, -way.y), tol, &mut cs);
            nodes.extend(cs.iter().map(|c| Node { p: c[0], hin: c[0], hout: c[1], smooth: true }));
            let m = nodes.len();
            for (i, c) in cs.iter().enumerate() {
                nodes[(first + i + 1) % m].hin = c[2];
            }
            continue;
        }
        let (a, b) = (p[0], p[n - 1]);
        nodes.push(Node::corner(a));
        if n < 3 || p.iter().all(|q| crate::geom::seg_dist(a, b, *q) <= tol.min(0.4)) {
            continue;
        }
        let k = 3.min(n - 1);
        let mut cs = vec![];
        lay(p, unit(sub(p[k], a)), unit(sub(p[n - 1 - k], b)), tol, &mut cs);
        nodes[first].hout = cs[0][1];
        for c in cs.windows(2) {
            nodes.push(Node { p: c[1][0], hin: c[0][2], hout: c[1][1], smooth: true });
        }
        // The corner this piece ends at is the first node of the next one.
        nodes.push(Node { p: b, hin: cs[cs.len() - 1][2], hout: b, smooth: false });
    }
    if !closed {
        nodes = join(nodes);
    }
    Contour { nodes, closed: true }
}

/// The two nodes at the end of a piece and the start of the next made one.
fn join(nodes: Vec<Node>) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::with_capacity(nodes.len());
    for q in nodes {
        match out.last_mut() {
            Some(l) if l.p.dist(q.p) < 1e-9 => l.hout = q.hout,
            _ => out.push(q),
        }
    }
    if out.len() > 1 && out[0].p.dist(out[out.len() - 1].p) < 1e-9 {
        let l = out.pop().unwrap();
        out[0].hin = l.hin;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace::{trace, TraceParams};

    fn picture(w: usize, h: usize, dark: f64, light: f64, inside: impl Fn(f64, f64) -> bool) -> ImageData {
        let mut r = 7u32;
        let gray = (0..w * h)
            .map(|i| {
                let n = (0..64).filter(|k| inside((i % w) as f64 + ((k % 8) as f64 + 0.5) / 8.0, (i / w) as f64 + ((k / 8) as f64 + 0.5) / 8.0)).count();
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                (light + (dark - light) * n as f64 / 64.0 + (r >> 24) as f64 / 255.0 * 4.0 - 2.0).clamp(0.0, 255.0).round() as u8
            })
            .collect();
        ImageData { name: "t".into(), px_w: w as u32, px_h: h as u32, gray, w: w as f64, h: h as f64, invert: false }
    }

    /// The edge of a grey disc is found within a small part of a pixel, with few nodes and at any size of the smoothing.
    #[test]
    fn a_disc_is_round_and_has_its_size() {
        for r in [6.0, 20.0, 45.0] {
            let im = picture(120, 120, 199.0, 245.0, |x, y| (x - 60.3).hypot(y - 59.6) < r);
            let t = auto_threshold(&im);
            assert!((217..=227).contains(&t), "{t}");
            for smoothing in [0.0, 3.0, 10.0] {
                let cs = trace(&im, &TraceParams { threshold: t, smoothing, ..Default::default() });
                assert_eq!(cs.len(), 1);
                assert!(cs[0].nodes.len() <= 16 && cs[0].nodes.iter().all(|n| n.smooth), "{r} {smoothing}: {} nodes", cs[0].nodes.len());
                let off = cs[0].flatten(0.01).pts.iter().map(|p| ((p.x - 60.3).hypot(p.y - 59.6) - r).abs()).fold(0.0, f64::max);
                assert!(off < 0.6, "{r} {smoothing}: {off}");
            }
        }
    }

    /// The corners of a turned square stay sharp and where they are, however much the line is smoothed.
    #[test]
    fn corners_stay() {
        let (s, c) = 0.3f64.sin_cos();
        let im = picture(120, 120, 20.0, 240.0, |x, y| ((x - 60.0) * c + (y - 60.0) * s).abs() < 30.0 && ((y - 60.0) * c - (x - 60.0) * s).abs() < 30.0);
        for smoothing in [0.0, 5.0, 10.0] {
            let cs = trace(&im, &TraceParams { threshold: auto_threshold(&im), smoothing, ..Default::default() });
            assert!(cs.len() == 1 && cs[0].nodes.len() == 4, "{smoothing}: {:?}", cs[0].nodes.len());
            for (a, b) in [(-30.0, -30.0), (30.0, -30.0), (30.0, 30.0), (-30.0, 30.0)] {
                let q = Pt::new(60.0 + a * c - b * s, 60.0 + a * s + b * c);
                assert!(cs[0].nodes.iter().any(|n| n.p.dist(q) < 0.4), "{smoothing}: {q:?}");
            }
        }
    }

    /// The end of a line four pixels wide has two corners near to each other: both stay, and the line its width.
    #[test]
    fn the_end_of_a_thin_line_stays_square() {
        for (x0, wide) in [(20.0, 4.0), (20.7, 5.0), (20.5, 4.0), (20.0, 7.0)] {
            let im = picture(60, 60, 30.0, 245.0, |x, y| (x0..x0 + wide).contains(&x) && (10.0..49.7).contains(&y));
            for smoothing in [0.0, 3.0, 10.0] {
                let cs = trace(&im, &TraceParams { threshold: auto_threshold(&im), smoothing, ..Default::default() });
                assert!(cs.len() == 1 && cs[0].nodes.len() <= 8, "{x0} {smoothing}: {:?}", cs[0].nodes.iter().map(|n| n.p).collect::<Vec<_>>());
                for (x, y) in [(x0, 10.0), (x0 + wide, 10.0), (x0 + wide, 49.7), (x0, 49.7)] {
                    assert!(cs[0].nodes.iter().any(|n| n.p.dist(Pt::new(x, y)) < 0.5), "{x0} {smoothing}: {x} {y} {:?}", cs[0].nodes.iter().map(|n| n.p).collect::<Vec<_>>());
                }
            }
        }
    }

    /// A slanted edge of a picture without greys is all steps: the smoothing takes them out.
    #[test]
    fn the_steps_of_a_slanted_edge_are_taken_out() {
        let edge = |x: f64| 30.0 + x * 0.13;
        let mut im = picture(200, 90, 0.0, 255.0, |x, y| y > edge(x));
        im.gray.iter_mut().for_each(|g| *g = if *g < 128 { 0 } else { 255 });
        let off = |smoothing: f64| {
            let cs = trace(&im, &TraceParams { smoothing, tolerance: 0.2, ..Default::default() });
            let e: Vec<f64> = cs[0].flatten(0.01).pts.iter().filter(|p| p.x > 15.0 && p.x < 185.0 && p.y < 70.0).map(|p| (p.y - edge(p.x)).abs()).collect();
            e.iter().fold(0.0, |m: f64, v| m.max(*v))
        };
        let (rough, calm) = (off(0.0), off(10.0));
        assert!(rough > 0.3 && calm < 0.15, "{rough} {calm}");
    }

    /// A big picture made smaller keeps the greys of its edges, so the line of the preview is that of the result.
    #[test]
    fn a_smaller_picture_has_the_same_line() {
        let im = picture(900, 600, 60.0, 250.0, |x, y| (x - 450.0).hypot(y - 300.0) < 200.0);
        let small = shrunk(&im, 300);
        assert_eq!((small.px_w, small.px_h, small.w, small.h), (300, 200, 900.0, 600.0));
        let p = TraceParams { threshold: auto_threshold(&im), min_area: 90.0, ..Default::default() };
        let (a, b) = (trace(&im, &p), trace(&small, &p.scaled(1.0 / 3.0)));
        assert!(a.len() == 1 && b.len() == 1);
        for c in [&a[0], &b[0]] {
            assert!(c.flatten(0.05).pts.iter().all(|q| ((q.x - 450.0).hypot(q.y - 300.0) - 200.0).abs() < 1.0));
        }
    }
}

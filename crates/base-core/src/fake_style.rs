//! Bold and italic made from the outlines, for a font without a bold or an italic face of its own (Arial Black, a font of one face,
//! the fonts of the program): the letters are made thicker or slanted as other programs do then.
use crate::bezier::Contour;
use crate::geom::Pt;

/// How much thicker a made bold letter gets, all in all, as a part of the size of the text (each side half of it).
pub const BOLD: f64 = 1.0 / 24.0;
/// How far a made italic leans: the tangent of 12°.
pub const SLANT: f64 = 0.2126;

/// What a face has to be given for the text: made bold, made italic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fake {
    pub bold: bool,
    pub italic: bool,
}

/// The signed area of the outlines of a letter (their nodes taken as a polygon): its sign tells which side of the lines is inside.
fn area(cs: &[Contour]) -> f64 {
    cs.iter()
        .filter(|c| c.closed)
        .map(|c| {
            let n = c.nodes.len();
            (0..n).map(|i| {
                let (a, b) = (c.nodes[i].p, c.nodes[(i + 1) % n].p);
                a.x * b.y - b.x * a.y
            })
            .sum::<f64>()
        })
        .sum::<f64>()
        / 2.0
}

/// Make the closed outlines of one letter `d` thicker on each side: every point of the outline and of its handles moves out, along the
/// middle of the two lines that meet at it, so the lines stay parallel to where they were.
pub fn embolden(cs: &mut [Contour], d: f64) {
    let a = area(cs);
    if a == 0.0 || d == 0.0 {
        return;
    }
    // The outer side of a line going along `u` is to its right when the inside is to its left (a positive area), and the other way.
    let side = if a > 0.0 { 1.0 } else { -1.0 };
    let out = |u: Pt| Pt::new(u.y * side, -u.x * side);
    for c in cs.iter_mut().filter(|c| c.closed && c.nodes.len() >= 2) {
        // The points of the outline in order: the handle coming in, the node, the handle going out (a handle on its node is left out).
        // (node, 0 = in, 1 = the node, 2 = out)
        let mut seq: Vec<(usize, u8, Pt)> = vec![];
        for (i, n) in c.nodes.iter().enumerate() {
            if n.hin.dist(n.p) > 1e-12 {
                seq.push((i, 0, n.hin));
            }
            seq.push((i, 1, n.p));
            if n.hout.dist(n.p) > 1e-12 {
                seq.push((i, 2, n.hout));
            }
        }
        let m = seq.len();
        let unit = |v: Pt| {
            let l = v.x.hypot(v.y);
            (l > 1e-12).then(|| Pt::new(v.x / l, v.y / l))
        };
        let moves: Vec<Pt> = (0..m)
            .map(|j| {
                let p = seq[j].2;
                // The nearest point before and after that is somewhere else.
                let before = (1..m).map(|k| seq[(j + m - k) % m].2).find_map(|q| unit(Pt::new(p.x - q.x, p.y - q.y)));
                let after = (1..m).map(|k| seq[(j + k) % m].2).find_map(|q| unit(Pt::new(q.x - p.x, q.y - p.y)));
                let (Some(u1), Some(u2)) = (before, after) else { return Pt::new(0.0, 0.0) };
                let (n1, n2) = (out(u1), out(u2));
                let cos = n1.x * n2.x + n1.y * n2.y;
                let sum = Pt::new(n1.x + n2.x, n1.y + n2.y);
                if 1.0 + cos > 0.25 {
                    // The point where both lines, each moved `d` out, meet.
                    Pt::new(sum.x * d / (1.0 + cos), sum.y * d / (1.0 + cos))
                } else {
                    // A very sharp tip would shoot far out: it moves only `d`, along the middle.
                    unit(sum).map(|v| Pt::new(v.x * d, v.y * d)).unwrap_or(Pt::new(0.0, 0.0))
                }
            })
            .collect();
        for (j, (i, what, _)) in seq.iter().enumerate() {
            let v = moves[j];
            let n = &mut c.nodes[*i];
            let mv = |q: &mut Pt| *q = Pt::new(q.x + v.x, q.y + v.y);
            match what {
                0 => mv(&mut n.hin),
                2 => mv(&mut n.hout),
                _ => {
                    // A handle that lies on its node goes with it.
                    let (hin, hout) = (n.hin.dist(n.p) <= 1e-12, n.hout.dist(n.p) <= 1e-12);
                    mv(&mut n.p);
                    if hin {
                        n.hin = n.p;
                    }
                    if hout {
                        n.hout = n.p;
                    }
                }
            }
        }
    }
}

/// Lean the outlines of a letter to the right, the more the higher above `baseline` (y grows downwards).
pub fn slant(cs: &mut [Contour], baseline: f64, k: f64) {
    let lean = |q: &mut Pt| q.x += (baseline - q.y) * k;
    for n in cs.iter_mut().flat_map(|c| c.nodes.iter_mut()) {
        lean(&mut n.p);
        lean(&mut n.hin);
        lean(&mut n.hout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bezier::Node;

    fn square(reverse: bool) -> Contour {
        let mut pts = vec![Pt::new(0.0, 0.0), Pt::new(10.0, 0.0), Pt::new(10.0, 10.0), Pt::new(0.0, 10.0)];
        if reverse {
            pts.reverse();
        }
        Contour { nodes: pts.into_iter().map(Node::corner).collect(), closed: true }
    }

    #[test]
    fn a_square_grows_on_every_side_whichever_way_it_runs() {
        for reverse in [false, true] {
            let mut cs = vec![square(reverse)];
            embolden(&mut cs, 1.0);
            let xs: Vec<f64> = cs[0].nodes.iter().map(|n| n.p.x).collect();
            let ys: Vec<f64> = cs[0].nodes.iter().map(|n| n.p.y).collect();
            let (x0, x1) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
            let (y0, y1) = (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max));
            assert!((x0 + 1.0).abs() < 1e-9 && (x1 - 11.0).abs() < 1e-9 && (y0 + 1.0).abs() < 1e-9 && (y1 - 11.0).abs() < 1e-9, "{reverse}: {xs:?} {ys:?}");
        }
    }

    #[test]
    fn a_hole_gets_smaller() {
        // A ring: the outside one way, the hole the other way, as in a font.
        let outer = Contour { nodes: [(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)].map(|(x, y)| Node::corner(Pt::new(x, y))).to_vec(), closed: true };
        let hole = Contour { nodes: [(10.0, 10.0), (10.0, 20.0), (20.0, 20.0), (20.0, 10.0)].map(|(x, y)| Node::corner(Pt::new(x, y))).to_vec(), closed: true };
        let mut cs = vec![outer, hole];
        embolden(&mut cs, 1.0);
        let hx: Vec<f64> = cs[1].nodes.iter().map(|n| n.p.x).collect();
        assert!(hx.iter().all(|x| (*x - 11.0).abs() < 1e-9 || (*x - 19.0).abs() < 1e-9), "{hx:?}");
        assert!(cs[0].nodes.iter().any(|n| (n.p.x + 1.0).abs() < 1e-9));
    }

    #[test]
    fn a_slant_moves_the_top_and_keeps_the_baseline() {
        let mut cs = vec![square(false)];
        slant(&mut cs, 10.0, SLANT);
        assert!((cs[0].nodes[0].p.x - 10.0 * SLANT).abs() < 1e-9);
        assert_eq!(cs[0].nodes[3].p.x, 0.0);
    }
}

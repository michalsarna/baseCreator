//! Bold and italic made from the outlines, for a font without a bold or an italic face of its own (Arial Black, a font of one face,
//! the fonts of the program): the letters are made thicker or slanted as other programs do then.
use crate::bezier::Contour;
use crate::geom::{Polyline, Pt};
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};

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

/// Make the closed outlines of one letter `d` thicker on each side. They are taken as lines `tol` apart from the curves, filled as fonts
/// are (the non-zero rule: parts of a letter lying over each other add up), and grown with sharp corners. Moving the points of the
/// curves out instead crossed the lines in the narrow notches (the end of the bar of an e, the hook of a g), and those loops would be
/// cut as lines of their own.
pub fn embolden(cs: &[Contour], d: f64, tol: f64) -> Vec<Contour> {
    let rings: Vec<Vec<[f64; 2]>> = cs.iter().filter(|c| c.closed).map(|c| c.flatten(tol).pts.iter().map(|q| [q.x, q.y]).collect::<Vec<_>>()).filter(|r| r.len() >= 3).collect();
    if rings.is_empty() || d <= 0.0 {
        return cs.to_vec();
    }
    let shapes = rings.overlay(&Vec::<Vec<[f64; 2]>>::new(), OverlayRule::Subject, FillRule::NonZero);
    // Sharp corners stay sharp; a tip narrower than about 10 degrees is cut off so it does not shoot far out.
    let style = OutlineStyle::new(d).line_join(LineJoin::Miter(0.18));
    shapes
        .outline(&style)
        .into_iter()
        .flatten()
        .filter(|r| r.len() >= 3)
        .map(|r| Contour::from_polyline(&Polyline::new(r.into_iter().map(|q| Pt::new(q[0], q[1])).collect(), true)))
        .collect()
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
            let cs = embolden(&[square(reverse)], 1.0, 0.01);
            assert_eq!(cs.len(), 1);
            let xs: Vec<f64> = cs[0].nodes.iter().map(|n| n.p.x).collect();
            let ys: Vec<f64> = cs[0].nodes.iter().map(|n| n.p.y).collect();
            let (x0, x1) = (xs.iter().cloned().fold(f64::MAX, f64::min), xs.iter().cloned().fold(f64::MIN, f64::max));
            let (y0, y1) = (ys.iter().cloned().fold(f64::MAX, f64::min), ys.iter().cloned().fold(f64::MIN, f64::max));
            assert!((x0 + 1.0).abs() < 1e-6 && (x1 - 11.0).abs() < 1e-6 && (y0 + 1.0).abs() < 1e-6 && (y1 - 11.0).abs() < 1e-6, "{reverse}: {xs:?} {ys:?}");
        }
    }

    #[test]
    fn a_hole_gets_smaller() {
        // A ring: the outside one way, the hole the other way, as in a font.
        let outer = Contour { nodes: [(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)].map(|(x, y)| Node::corner(Pt::new(x, y))).to_vec(), closed: true };
        let hole = Contour { nodes: [(10.0, 10.0), (10.0, 20.0), (20.0, 20.0), (20.0, 10.0)].map(|(x, y)| Node::corner(Pt::new(x, y))).to_vec(), closed: true };
        let cs = embolden(&[outer, hole], 1.0, 0.01);
        assert_eq!(cs.len(), 2);
        let xs = |c: &Contour| { let v: Vec<f64> = c.nodes.iter().map(|n| n.p.x).collect(); (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max)) };
        let (a, b) = (xs(&cs[0]), xs(&cs[1]));
        let (outer, hole) = if a.1 - a.0 > b.1 - b.0 { (a, b) } else { (b, a) };
        assert!((outer.0 + 1.0).abs() < 1e-6 && (outer.1 - 31.0).abs() < 1e-6, "{outer:?}");
        assert!((hole.0 - 11.0).abs() < 1e-6 && (hole.1 - 19.0).abs() < 1e-6, "{hole:?}");
    }

    #[test]
    fn a_slant_moves_the_top_and_keeps_the_baseline() {
        let mut cs = vec![square(false)];
        slant(&mut cs, 10.0, SLANT);
        assert!((cs[0].nodes[0].p.x - 10.0 * SLANT).abs() < 1e-9);
        assert_eq!(cs[0].nodes[3].p.x, 0.0);
    }
}

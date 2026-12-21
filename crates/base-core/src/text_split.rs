//! A text cut into pieces: its lines, its words or its letters, each a text of its own where it stood. Spaces and line ends are left out.
use crate::bend::{into_side, side_turn, Bend};
use crate::geom::{Pt, Xf};
use crate::text::TextData;

/// Into what a text is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    Lines,
    Words,
    Letters,
}

/// The pieces of `t` cut `how`: each a text of one line with the font and the settings of `t`, and the transform from its own
/// coordinates to those of `t`, so that it lies where its letters were. The pieces of a bent text follow its arc: each one straight,
/// turned the way the arc runs where its middle is.
pub fn split(t: &TextData, how: Split) -> Vec<(TextData, Xf)> {
    let size = t.size.max(0.1);
    let lines: Vec<Vec<char>> = t.text.split('\n').map(|l| l.chars().collect()).collect();
    // (line, first letter, after the last one, pen before the first, pen after the last)
    let mut runs: Vec<(usize, usize, usize, f64, f64)> = vec![];
    let mut ascent = size;
    crate::text::set(t, |li, up, pens, _| {
        ascent = up;
        let cs = &lines[li];
        let mut add = |a: usize, b: usize| runs.push((li, a, b, pens[a], pens[b]));
        match how {
            Split::Lines => {
                if let (Some(a), Some(b)) = (cs.iter().position(|c| !c.is_whitespace()), cs.iter().rposition(|c| !c.is_whitespace())) {
                    add(a, b + 1);
                }
            }
            Split::Words => {
                let mut start = None;
                for i in 0..=cs.len() {
                    let letter = cs.get(i).is_some_and(|c| !c.is_whitespace());
                    match (letter, start) {
                        (true, None) => start = Some(i),
                        (false, Some(a)) => {
                            add(a, i);
                            start = None;
                        }
                        _ => {}
                    }
                }
            }
            Split::Letters => (0..cs.len()).filter(|i| !cs[*i].is_whitespace()).for_each(|i| add(i, i + 1)),
        }
    });
    let bend = (t.bend != 0.0).then(|| crate::text::straight_box_way(t, t.bend_side).and_then(|(b, line)| Bend::new(&b, line, t.bend))).flatten();
    let (into, back) = (into_side(t.bend_side), side_turn(t.bend_side));
    runs.into_iter()
        .map(|(li, a, b, x0, x1)| {
            let piece = TextData { text: lines[li][a..b].iter().collect(), bend: 0.0, bend_side: false, ..t.clone() };
            let top = li as f64 * t.line_spacing * size;
            let mut xf = Xf::translate(x0, top);
            if let Some(bend) = &bend {
                // The middle of the piece on its baseline goes where the arc takes it, and the piece turns with the arc there.
                let mid = Pt::new((x0 + x1) / 2.0, top + ascent);
                let there = back.apply(bend.apply(into.apply(mid)));
                xf = xf.then(Xf::rotate_about(bend.turn_at(into.apply(mid)), mid)).then(Xf::translate(there.x - mid.x, there.y - mid.y));
            }
            (piece, xf)
        })
        .collect()
}

/// How many pieces `t` is cut into `how` (more than one: it can be cut).
pub fn count(t: &TextData, how: Split) -> usize {
    let lines = t.text.split('\n');
    match how {
        Split::Lines => lines.filter(|l| l.chars().any(|c| !c.is_whitespace())).count(),
        Split::Words => t.text.split_whitespace().count(),
        Split::Letters => t.text.chars().filter(|c| !c.is_whitespace()).count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bezier::Contour;

    /// The outlines of the pieces, each where it lies in `t`.
    fn pieces_outlines(t: &TextData, how: Split) -> Vec<Contour> {
        split(t, how).iter().flat_map(|(p, xf)| crate::text::contours(p).iter().map(|c| c.transformed(xf)).collect::<Vec<_>>()).collect()
    }

    fn same(a: &[Contour], b: &[Contour], tol: f64) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(c, d)| c.nodes.len() == d.nodes.len() && c.nodes.iter().zip(&d.nodes).all(|(m, n)| m.p.dist(n.p) < tol))
    }

    #[test]
    fn the_pieces_lie_where_the_letters_were() {
        for align in [0, 1, 2] {
            let t = TextData { text: " To jest  tekst\n\nktóry jest  wielolinijkowy ".into(), align, spacing: 0.05, ..Default::default() };
            let whole = crate::text::contours(&t);
            for (how, n, texts) in [
                (Split::Lines, 2, vec!["To jest  tekst", "który jest  wielolinijkowy"]),
                (Split::Words, 5, vec!["To", "jest", "tekst", "który", "jest", "wielolinijkowy"]),
                (Split::Letters, 34, vec![]),
            ] {
                let pieces = split(&t, how);
                let n = if how == Split::Words { texts.len() } else { n };
                assert_eq!(pieces.len(), n, "{how:?}");
                assert_eq!(count(&t, how), n, "{how:?}");
                if !texts.is_empty() {
                    assert_eq!(pieces.iter().map(|(p, _)| p.text.as_str()).collect::<Vec<_>>(), texts, "{how:?}");
                }
                assert!(pieces.iter().all(|(p, _)| !p.text.contains(char::is_whitespace) || how == Split::Lines));
                assert!(same(&pieces_outlines(&t, how), &whole, 1e-9), "{how:?} {align}: the same outlines in the same places");
            }
        }
    }

    #[test]
    fn the_letters_of_a_bent_text_follow_its_arc() {
        // Across the lines (left–right) the letters far from the middle are stretched, which a straight letter cannot be: a narrow text.
        for (bend, side, text, n) in [(120.0, false, "Wesołych\nŚwiąt", 13), (-90.0, false, "Wesołych\nŚwiąt", 13), (70.0, true, "W\ne\ns\no\nł\ny", 6)] {
            let t = TextData { text: text.into(), bend, bend_side: side, ..Default::default() };
            let pieces = split(&t, Split::Letters);
            assert_eq!(pieces.len(), n);
            // Each letter near the bent one: the middle of its box within a fraction of the size.
            let bent = crate::text::contours(&t);
            let all = crate::bend::box_of(&bent).unwrap();
            let made = crate::bend::box_of(&pieces_outlines(&t, Split::Letters)).unwrap();
            for (a, b) in [(all.min, made.min), (all.max, made.max)] {
                assert!(a.dist(b) < 0.25 * t.size, "{bend} {side}: {all:?} {made:?}");
            }
            assert!(pieces.iter().any(|(_, xf)| xf.a < 0.99), "turned with the arc");
        }
    }
}

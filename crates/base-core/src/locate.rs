//! Which object of the project a shape of a G-code program was made from, found by its place: the G-code has no ids of objects
//! (and a mill joins and widens the shapes it cuts), so the boxes of the shapes of the program are laid over the boxes of the
//! objects. How the program sits on the drawing (where its zero is, whether Y goes up, whether the side was turned over) is found
//! from all the shapes of the same side together: the drawing turned the four ways and moved so that most of its objects have a
//! shape of the program at their middle. The programs need not say how they place the drawing, and an edit by hand that moves the
//! whole program changes nothing.

/// A box: the lowest X and Y, the highest X and Y.
pub type Box2 = [f64; 4];

fn centre(b: &Box2) -> (f64, f64) {
    ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0)
}

fn area(b: &Box2) -> f64 {
    (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0)
}

/// The box `b` of the drawing as the program has it: turned over along X and/or Y, then moved by `t`.
fn placed(b: &Box2, flip: (bool, bool), t: (f64, f64)) -> Box2 {
    let (x0, x1) = if flip.0 { (-b[2], -b[0]) } else { (b[0], b[2]) };
    let (y0, y1) = if flip.1 { (-b[3], -b[1]) } else { (b[1], b[3]) };
    [x0 + t.0, y0 + t.1, x1 + t.0, y1 + t.1]
}

/// How the drawing lies in the program: the turn and the move with which most objects have the middle of a shape of the program at
/// their middle (to a millimetre). `None` when no two agree.
/// A turn of the drawing (along X, along Y) and a move.
type Placement = ((bool, bool), (f64, f64));

fn placement(shapes: &[Box2], objects: &[Box2]) -> Option<Placement> {
    use std::collections::HashMap;
    // The most votes, with their turn and move (to a millimetre).
    type Votes = (usize, (bool, bool), (i64, i64));
    let mut best: Option<Votes> = None;
    for flip in [(false, true), (false, false), (true, true), (true, false)] {
        let mut votes: HashMap<(i64, i64), usize> = HashMap::new();
        for o in objects {
            let (ox, oy) = centre(&placed(o, flip, (0.0, 0.0)));
            for s in shapes {
                let (sx, sy) = centre(s);
                *votes.entry(((sx - ox).round() as i64, (sy - oy).round() as i64)).or_default() += 1;
            }
        }
        if let Some((t, n)) = votes.into_iter().max_by_key(|(t, n)| (*n, std::cmp::Reverse(*t))) {
            if best.is_none_or(|b| n > b.0) {
                best = Some((n, flip, t));
            }
        }
    }
    let (n, flip, t) = best?;
    if n < 2 {
        return None;
    }
    // The move to a hair: the mean of the shapes that voted for it.
    let (mut sum, mut k) = ((0.0, 0.0), 0.0);
    for o in objects {
        let (ox, oy) = centre(&placed(o, flip, (0.0, 0.0)));
        for s in shapes {
            let (sx, sy) = centre(s);
            if ((sx - ox).round() as i64, (sy - oy).round() as i64) == t {
                sum = (sum.0 + sx - ox, sum.1 + sy - oy);
                k += 1.0;
            }
        }
    }
    Some((flip, (sum.0 / k, sum.1 / k)))
}

/// The object (`objects`: id and box in the drawing) that shape `shape` of the program was made from; `side` are the boxes of all
/// the shapes of the same side of the program (with `shape`), in its coordinates. The object that holds the shape (with a margin for
/// the width of the bit and a little more) and is the smallest such, else the one it overlaps most, else the nearest.
pub fn find(shape: &Box2, side: &[Box2], objects: &[(u64, Box2)]) -> Option<u64> {
    if objects.is_empty() {
        return None;
    }
    let boxes: Vec<Box2> = objects.iter().map(|o| o.1).collect();
    let (flip, t) = placement(side, &boxes).or_else(|| {
        // Too few to agree (one object, or one text cut letter by letter): the boxes of everything are laid on each other, Y up.
        let all = |b: &[Box2]| b.iter().copied().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        let (s, o) = (all(side).unwrap_or(*shape), all(&boxes)?);
        let flip = (false, true);
        let (sx, sy) = centre(&s);
        let (ox, oy) = centre(&placed(&o, flip, (0.0, 0.0)));
        Some((flip, (sx - ox, sy - oy)))
    })?;
    let size = (shape[2] - shape[0]).max(shape[3] - shape[1]);
    let margin = 2.0 + 0.05 * size;
    let mut holding: Option<(f64, u64)> = None;
    let mut overlap: Option<(f64, u64)> = None;
    let mut nearest: Option<(f64, u64)> = None;
    let (cx, cy) = centre(shape);
    for (id, b) in objects {
        let p = placed(b, flip, t);
        if p[0] - margin <= shape[0] && p[1] - margin <= shape[1] && p[2] + margin >= shape[2] && p[3] + margin >= shape[3] {
            let a = area(&p);
            if holding.is_none_or(|h| a < h.0) {
                holding = Some((a, *id));
            }
        }
        let common = area(&[p[0].max(shape[0]), p[1].max(shape[1]), p[2].min(shape[2]), p[3].min(shape[3])]);
        if common > 0.0 && overlap.is_none_or(|o| common > o.0) {
            overlap = Some((common, *id));
        }
        let (px, py) = centre(&p);
        let d = (px - cx).hypot(py - cy);
        if nearest.is_none_or(|n| d < n.0) {
            nearest = Some((d, *id));
        }
    }
    holding.or(overlap).or(nearest).map(|h| h.1)
}

/// The objects of `scene` on the layers that are made (`made`), with their boxes: what [`find`] looks among.
pub fn objects(scene: &crate::scene::Scene, made: impl Fn(usize) -> bool) -> Vec<(u64, Box2)> {
    scene.shapes.iter().filter(|s| made(s.layer)).filter_map(|s| s.bounds().map(|b| (s.id, [b.min.x, b.min.y, b.max.x, b.max.y]))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The drawing (Y down, on a work area 300 high) as a program has it: Y up, the zero at `zero`, turned along X for side B.
    fn program(b: &Box2, zero: (f64, f64), turned: bool, grow: f64) -> Box2 {
        let (x0, x1) = if turned { (500.0 - b[2], 500.0 - b[0]) } else { (b[0], b[2]) };
        [x0 - zero.0 - grow, 300.0 - b[3] - zero.1 - grow, x1 - zero.0 + grow, 300.0 - b[1] - zero.1 + grow]
    }

    #[test]
    fn the_shape_of_a_program_is_found_on_the_drawing_wherever_the_program_puts_its_zero_and_on_a_side_turned_over() {
        let objects: Vec<(u64, Box2)> = vec![
            (1, [10.0, 10.0, 60.0, 40.0]),
            (2, [100.0, 20.0, 130.0, 50.0]),
            (3, [200.0, 150.0, 260.0, 210.0]),
            // A text: its letters are cut one by one, each inside it.
            (4, [20.0, 200.0, 180.0, 240.0]),
            (5, [140.0, 90.0, 150.0, 100.0]),
            // Off the work area: not in the program.
            (6, [600.0, 600.0, 650.0, 650.0]),
        ];
        let letters: Vec<Box2> = (0..5).map(|i| [25.0 + i as f64 * 30.0, 205.0, 45.0 + i as f64 * 30.0, 235.0]).collect();
        for (zero, turned, grow) in [((0.0, 0.0), false, 1.5), ((250.0, 150.0), false, 0.0), ((0.0, 0.0), true, 3.175), ((-40.0, 300.0), true, 0.5)] {
            let mut cut: Vec<(u64, Box2)> = objects.iter().filter(|o| o.0 != 4 && o.0 != 6).map(|o| (o.0, program(&o.1, zero, turned, grow))).collect();
            cut.extend(letters.iter().map(|l| (4, program(l, zero, turned, grow))));
            let side: Vec<Box2> = cut.iter().map(|c| c.1).collect();
            for (id, b) in &cut {
                assert_eq!(find(b, &side, &objects), Some(*id), "zero {zero:?}, turned {turned}");
            }
        }
    }

    #[test]
    fn one_object_alone_is_found_too() {
        let objects = vec![(7, [10.0, 10.0, 60.0, 40.0])];
        let shape = [3.0, 5.0, 53.0, 35.0];
        assert_eq!(find(&shape, &[shape], &objects), Some(7));
        assert_eq!(find(&shape, &[shape], &[]), None);
    }
}

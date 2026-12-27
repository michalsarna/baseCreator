//! Which shapes are filled together. A shape with a hole can be one object with two outlines, or a group in which the outline and the
//! hole are objects of their own (what *Trace image* makes). The work of a layer fills all its outlines at once, so there a hole stays
//! a hole; a place that fills one shape after another asks here first.
use crate::geom::{Polyline, Pt, Rect};
use crate::scene::{Kind, Shape};
use rayon::prelude::*;
use std::collections::HashMap;

/// An outline with its sides sorted into rows, so a point is compared with a few of them only.
struct Ring {
    bounds: Rect,
    row: f64,
    rows: Vec<Vec<(Pt, Pt)>>,
}

impl Ring {
    fn new(p: &Polyline) -> Option<Ring> {
        let bounds = p.bounds().filter(|_| p.closed && p.pts.len() >= 3)?;
        let n = (p.pts.len() / 4).clamp(1, 4096);
        let row = ((bounds.max.y - bounds.min.y) / n as f64).max(1e-9);
        let mut rows = vec![vec![]; n];
        let at = |y: f64| (((y - bounds.min.y) / row).max(0.0) as usize).min(n - 1);
        for (i, a) in p.pts.iter().enumerate() {
            let b = p.pts[(i + 1) % p.pts.len()];
            rows[at(a.y.min(b.y))..=at(a.y.max(b.y))].iter_mut().for_each(|r| r.push((*a, b)));
        }
        Some(Ring { bounds, row, rows })
    }
    fn contains(&self, p: Pt) -> bool {
        self.bounds.contains(p) && {
            let at = (((p.y - self.bounds.min.y) / self.row) as usize).min(self.rows.len() - 1);
            self.rows[at].iter().filter(|(a, b)| (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x).count() % 2 == 1
        }
    }
    fn size(&self) -> f64 {
        (self.bounds.max.x - self.bounds.min.x) * (self.bounds.max.y - self.bounds.min.y)
    }
}

/// The shapes (with their outlines) that are filled together by the even-odd rule, as places in the list: a closed shape that lies
/// wholly inside another one of the same group and layer goes with it. All others stay alone. In the order of the list.
pub fn parts(shapes: &[(&Shape, Vec<Polyline>)]) -> Vec<Vec<usize>> {
    let mut together: HashMap<(usize, u64), Vec<usize>> = HashMap::new();
    for (i, (s, _)) in shapes.iter().enumerate() {
        if let Some(g) = s.group_ids().last().filter(|_| !s.nest_area && !matches!(s.kind, Kind::Image(_))) {
            together.entry((s.layer, g)).or_default().push(i);
        }
    }
    let mut part: Vec<usize> = (0..shapes.len()).collect();
    for all in together.into_values().filter(|v| v.len() > 1) {
        let rings: Vec<(usize, Ring)> = all.iter().flat_map(|&i| shapes[i].1.iter().filter_map(move |p| Ring::new(p).map(|r| (i, r)))).collect();
        // The smallest outline round each shape is enough: that one goes with the one round it.
        let round: Vec<(usize, usize)> = all
            .par_iter()
            .filter_map(|&i| {
                let own: Vec<&Polyline> = shapes[i].1.iter().filter(|p| p.closed && p.pts.len() >= 3).collect();
                let b = own.iter().filter_map(|p| p.bounds()).reduce(Rect::union)?;
                let mut near: Vec<&(usize, Ring)> = rings.iter().filter(|(j, r)| *j != i && r.bounds.contains(b.min) && r.bounds.contains(b.max)).collect();
                near.sort_by(|x, y| x.1.size().total_cmp(&y.1.size()));
                near.into_iter().find(|(_, r)| own.iter().all(|p| p.pts.iter().all(|q| r.contains(*q)))).map(|(j, _)| (i, *j))
            })
            .collect();
        for (i, j) in round {
            let (a, b) = (root(&mut part, i), root(&mut part, j));
            part[a.max(b)] = a.min(b);
        }
    }
    let mut out: Vec<Vec<usize>> = vec![];
    let mut place: HashMap<usize, usize> = HashMap::new();
    for i in 0..shapes.len() {
        let r = root(&mut part, i);
        let at = *place.entry(r).or_insert_with(|| { out.push(vec![]); out.len() - 1 });
        out[at].push(i);
    }
    out
}

fn root(part: &mut [usize], mut i: usize) -> usize {
    while part[i] != i {
        part[i] = part[part[i]];
        i = part[i];
    }
    i
}

/// The outlines of the shapes, those that are filled together in one list (see `parts`).
pub fn outlines<'a>(shapes: impl IntoIterator<Item = &'a Shape>) -> Vec<Vec<Polyline>> {
    let mut all: Vec<(&Shape, Vec<Polyline>)> = shapes.into_iter().map(|s| (s, s.polys())).collect();
    parts(&all).into_iter().map(|p| p.into_iter().flat_map(|i| std::mem::take(&mut all[i].1)).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Xf;
    use crate::groups::Unit;
    use crate::scene::Scene;

    fn square(s: &mut Scene, x: f64, y: f64, w: f64) -> u64 {
        let p = [(x, y), (x + w, y), (x + w, y + w), (x, y + w)].map(|(x, y)| Pt::new(x, y)).to_vec();
        s.add(0, Kind::Path(vec![Polyline::new(p, true)]), Xf::IDENTITY)
    }

    /// A path that ends where it starts but is not marked as closed (from a file, or drawn by hand) is filled; one with a gap is not.
    #[test]
    fn a_path_that_looks_closed_is_filled() {
        let path = |end: f64| {
            let mut c = crate::bezier::Contour::rect(10.0, 10.0);
            c.nodes.push(crate::bezier::Node::corner(Pt::new(0.0, end)));
            c.closed = false;
            let mut s = Scene::default();
            s.add(0, Kind::Bezier(vec![c]), Xf::scale(5.0, 5.0));
            let view = Rect { min: Pt::new(-1.0, -1.0), max: Pt::new(99.0, 99.0) };
            [s.shapes[0].polys(), s.shapes[0].polys_in_view(0.01, &view)].map(|p| (p[0].closed, p[0].pts.len()))
        };
        assert_eq!(path(0.0), [(true, 4); 2]);
        assert_eq!(path(0.1), [(false, 5); 2]);
    }

    #[test]
    fn a_hole_of_a_group_goes_with_its_outline() {
        let mut s = Scene::default();
        // A ring with an island in its hole, a square beside it, and one that lies over the edge of the ring.
        let ids = [square(&mut s, 0.0, 0.0, 30.0), square(&mut s, 5.0, 5.0, 20.0), square(&mut s, 10.0, 10.0, 5.0), square(&mut s, 50.0, 0.0, 10.0), square(&mut s, 25.0, 0.0, 10.0)];
        let of = |s: &Scene| parts(&s.shapes.iter().map(|s| (s, s.polys())).collect::<Vec<_>>());
        assert_eq!(of(&s).len(), 5, "without a group every object is on its own");
        s.group_units(&ids.map(|id| Unit { group: None, ids: vec![id] })).unwrap();
        assert_eq!(of(&s), [vec![0, 1, 2], vec![3], vec![4]]);
        assert_eq!(outlines(&s.shapes)[0].len(), 3);
        // On another layer the inner square is no hole.
        s.shapes[1].layer = 1;
        assert_eq!(of(&s), [vec![0, 2], vec![1], vec![3], vec![4]]);
    }
}

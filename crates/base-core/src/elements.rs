//! The elements of a job made one after the other, and their order. An element is a group that has no groups inside it, or a shape
//! that is in no such group: a shape put straight into a group of groups is an element of its own. So a drawing that was grouped as a
//! whole, to be moved in one piece, is still made part by part.
use crate::geom::{Polyline, Pt, Rect};
use crate::scene::{Scene, Shape};
use std::collections::{HashMap, HashSet};

/// Boxes that reach out of another by less than this (mm) count as inside it: a tab drawn on the edge of its plate.
const EDGE: f64 = 0.1;

struct Element<'a> {
    shapes: Vec<&'a Shape>,
    /// The box of its shapes, if any has one.
    bounds: Option<Rect>,
}

/// The elements of `shapes` (all or some of `scene`) in the order they are made, each its shapes in the order of the drawing, and the
/// middle of the last one. The next element is the one nearest to where the last was (the first: to `from`), but what lies inside
/// another is made before it: a part that is cut out first would move, and its holes with it.
///
/// `areas` tells for a shape whether its closed lines are worked as areas (filled, cleared, cut beside the line) and on which layer:
/// there a shape inside another is its hole, so such elements of one layer are made together.
pub fn by_distance<'a>(scene: &Scene, shapes: &[&'a Shape], from: Pt, areas: &dyn Fn(&Shape) -> Option<usize>) -> (Vec<Vec<&'a Shape>>, Pt) {
    let mut left = with_holes(of_groups(scene, shapes), areas);
    // How many elements inside each one are still to be made.
    let inside = |a: &Element, b: &Element| a.bounds.zip(b.bounds).is_some_and(|(a, b)| lies_in(&a, &b));
    let mut waits: Vec<usize> = left.iter().map(|b| left.iter().filter(|a| inside(a, b)).count()).collect();
    let middle = |e: &Element| e.bounds.map_or(Pt::new(0.0, 0.0), |b| b.center());
    let (mut at, mut out) = (from, vec![]);
    while !left.is_empty() {
        let next = (0..left.len()).filter(|i| waits[*i] == 0).min_by(|a, b| middle(&left[*a]).dist(at).total_cmp(&middle(&left[*b]).dist(at)));
        // The smallest box has nothing inside, so there always is one.
        let i = next.unwrap_or(0);
        waits.remove(i);
        let done = left.remove(i);
        for (w, b) in waits.iter_mut().zip(&left) {
            *w -= usize::from(inside(&done, b));
        }
        at = middle(&done);
        out.push(done.shapes);
    }
    (out, at)
}

/// Does the box `a` lie in `b`, which is clearly bigger?
fn lies_in(a: &Rect, b: &Rect) -> bool {
    let size = |r: &Rect| (r.width(), r.height());
    let ((aw, ah), (bw, bh)) = (size(a), size(b));
    a.min.x >= b.min.x - EDGE && a.min.y >= b.min.y - EDGE && a.max.x <= b.max.x + EDGE && a.max.y <= b.max.y + EDGE && aw + ah + 4.0 * EDGE < bw + bh
}

/// The shapes put together by the smallest groups.
fn of_groups<'a>(scene: &Scene, shapes: &[&'a Shape]) -> Vec<Element<'a>> {
    // The groups with groups inside, in the whole drawing: what is an element does not hang on the layer.
    let mut outer: HashSet<u64> = HashSet::new();
    for s in &scene.shapes {
        let ids: Vec<u64> = s.group_ids().collect();
        outer.extend(ids.iter().rev().skip(1));
    }
    let mut out: Vec<Element> = vec![];
    let mut at: HashMap<u64, usize> = HashMap::new();
    for &s in shapes {
        let group = s.group_ids().last().filter(|g| !outer.contains(g));
        match group.and_then(|g| at.get(&g)) {
            Some(i) => out[*i].add(s),
            None => {
                if let Some(g) = group {
                    at.insert(g, out.len());
                }
                out.push(Element { shapes: vec![s], bounds: s.bounds() });
            }
        }
    }
    out
}

impl<'a> Element<'a> {
    fn add(&mut self, s: &'a Shape) {
        self.shapes.push(s);
        self.bounds = [self.bounds, s.bounds()].into_iter().flatten().reduce(Rect::union);
    }
}

/// The elements with those put together that are holes of one another on a layer worked as areas.
fn with_holes<'a>(elements: Vec<Element<'a>>, areas: &dyn Fn(&Shape) -> Option<usize>) -> Vec<Element<'a>> {
    // The closed lines of the elements that are worked as areas, with their layers.
    let closed: Vec<Vec<(usize, Polyline)>> = elements
        .iter()
        .map(|e| e.shapes.iter().filter_map(|s| areas(s).map(|l| (l, s))).flat_map(|(l, s)| s.polys().into_iter().filter(|p| p.closed && p.pts.len() > 2).map(move |p| (l, p))).collect())
        .collect();
    let mut root: Vec<usize> = (0..elements.len()).collect();
    fn top(root: &[usize], mut i: usize) -> usize {
        while root[i] != i {
            i = root[i];
        }
        i
    }
    for i in 0..elements.len() {
        for j in i + 1..elements.len() {
            if closed[i].is_empty() || closed[j].is_empty() || top(&root, i) == top(&root, j) {
                continue;
            }
            let apart = elements[i].bounds.zip(elements[j].bounds).is_none_or(|(a, b)| a.max.x < b.min.x || b.max.x < a.min.x || a.max.y < b.min.y || b.max.y < a.min.y);
            if !apart && closed[i].iter().any(|(l, p)| closed[j].iter().any(|(m, q)| l == m && (q.pts.iter().any(|x| p.contains(*x)) || p.pts.iter().any(|x| q.contains(*x))))) {
                let (a, b) = (top(&root, i), top(&root, j));
                root[a.max(b)] = a.min(b);
            }
        }
    }
    if root.iter().enumerate().all(|(i, r)| i == *r) {
        return elements;
    }
    let order: HashMap<u64, usize> = elements.iter().flat_map(|e| e.shapes.iter().map(|s| s.id)).enumerate().map(|(i, id)| (id, i)).collect();
    let mut out: Vec<Option<Element>> = vec![];
    for (i, e) in elements.into_iter().enumerate() {
        let r = top(&root, i);
        out.push(None);
        if r == i {
            out[i] = Some(e);
        } else if let Some(to) = out[r].as_mut() {
            e.shapes.into_iter().for_each(|s| to.add(s));
            to.shapes.sort_by_key(|s| order[&s.id]);
        }
    }
    out.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Xf;
    use crate::groups::Level;
    use crate::scene::Kind;

    fn rect(s: &mut Scene, layer: usize, x: f64, y: f64, w: f64, groups: &[u64]) -> u64 {
        let id = s.add(layer, Kind::Rect { w, h: w }, Xf::translate(x, y));
        s.shapes.last_mut().unwrap().set_group_path(groups.iter().map(|g| Level { id: *g, name: String::new() }).collect());
        id
    }

    fn order(s: &Scene, areas: &dyn Fn(&Shape) -> Option<usize>) -> Vec<Vec<u64>> {
        by_distance(s, &s.shapes.iter().collect::<Vec<_>>(), Pt::new(0.0, 0.0), areas).0.into_iter().map(|e| e.iter().map(|s| s.id).collect()).collect()
    }

    #[test]
    fn a_drawing_grouped_as_a_whole_is_made_part_by_part_from_the_inside_out() {
        let mut s = Scene::default();
        // All in group 1: a plate, a window in it, and a group of two holes.
        let plate = rect(&mut s, 0, 0.0, 0.0, 100.0, &[1]);
        let window = rect(&mut s, 0, 30.0, 30.0, 40.0, &[1]);
        let a = rect(&mut s, 0, 2.0, 2.0, 5.0, &[1, 2]);
        let b = rect(&mut s, 0, 10.0, 2.0, 5.0, &[1, 2]);
        assert_eq!(order(&s, &|_| None), vec![vec![a, b], vec![window], vec![plate]]);
        // A group without groups inside stays one element, and a shape in no group is one.
        let c = rect(&mut s, 0, 200.0, 0.0, 5.0, &[3]);
        let d = rect(&mut s, 0, 210.0, 0.0, 5.0, &[3]);
        let e = rect(&mut s, 0, 300.0, 0.0, 5.0, &[]);
        assert_eq!(order(&s, &|_| None)[3..], [vec![c, d], vec![e]]);
        // On a layer of its own the plate is still no element with the window: the groups of the whole drawing count.
        let two: Vec<&Shape> = s.shapes.iter().filter(|s| [plate, window].contains(&s.id)).collect();
        assert_eq!(by_distance(&s, &two, Pt::new(0.0, 0.0), &|_| None).0.len(), 2);
    }

    #[test]
    fn a_hole_is_filled_with_the_shape_round_it() {
        let mut s = Scene::default();
        let plate = rect(&mut s, 0, 0.0, 0.0, 100.0, &[]);
        let other = rect(&mut s, 1, 5.0, 5.0, 5.0, &[]);
        let hole = rect(&mut s, 0, 30.0, 30.0, 40.0, &[]);
        let beside = rect(&mut s, 0, 200.0, 0.0, 10.0, &[]);
        assert_eq!(order(&s, &|s| Some(s.layer)), vec![vec![other], vec![plate, hole], vec![beside]], "another layer has holes of its own");
        assert_eq!(order(&s, &|_| None), vec![vec![other], vec![hole], vec![plate], vec![beside]]);
    }

    #[test]
    fn the_same_shape_twice_waits_for_nothing() {
        let mut s = Scene::default();
        let a = rect(&mut s, 0, 0.0, 0.0, 10.0, &[]);
        let b = rect(&mut s, 0, 0.0, 0.0, 10.0, &[]);
        assert_eq!(order(&s, &|_| None), vec![vec![a], vec![b]]);
        assert!(order(&Scene::default(), &|_| None).is_empty());
    }
}

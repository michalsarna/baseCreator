//! The flattened outlines of the shapes on the screen, kept from frame to frame. Flattening a traced picture or a text takes far longer
//! than moving its points, and one frame of the editor asks for the same outlines a dozen times (to draw them, for the frame of the
//! selection, for what is under the mouse).
//!
//! An outline is found by the content of the shape (a hash of all its nodes), not by its id: a shape may be changed anywhere and in any
//! way, and is then simply another content. Only a thread that asked for it with [`enable`] keeps outlines: the window does, the jobs
//! that go once through every shape do not.
use crate::geom::{Polyline, Pt, Rect, Xf};
use crate::scene::{Kind, Shape, DEFAULT_FLATTEN_TOL};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// The outlines of a shape before its transform.
pub struct Outline {
    pub polys: Vec<Polyline>,
    hull: OnceCell<Vec<Pt>>,
}

impl Outline {
    /// The box of the outlines moved by `xf`. The corners of the convex hull are enough for it, whatever the transform.
    pub fn bounds(&self, xf: &Xf) -> Option<Rect> {
        let hull = self.hull.get_or_init(|| {
            let pts: Vec<(f64, f64)> = self.polys.iter().flat_map(|p| &p.pts).map(|p| (p.x, p.y)).collect();
            crate::hull::convex_hull(&pts).into_iter().map(|(x, y)| Pt::new(x, y)).collect()
        });
        let mut it = hull.iter().map(|p| xf.apply(*p));
        let first = it.next()?;
        Some(it.fold(Rect { min: first, max: first }, |r, p| Rect {
            min: Pt::new(r.min.x.min(p.x), r.min.y.min(p.y)),
            max: Pt::new(r.max.x.max(p.x), r.max.y.max(p.y)),
        }))
    }
}

/// How many points (16 bytes each) are kept before the older half goes.
const MAX_POINTS: usize = 3_000_000;

/// Two generations: what was not asked for since the last turn goes at the next one.
#[derive(Default)]
struct Cache {
    on: bool,
    new: HashMap<(u64, usize), Rc<Outline>>,
    old: HashMap<(u64, usize), Rc<Outline>>,
    points: usize,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::default();
}

/// Keep outlines on this thread from now on.
pub fn enable() {
    CACHE.with(|c| c.borrow_mut().on = true);
}

const K: u64 = 0x9E37_79B9_7F4A_7C15;

fn mix(h: u64, v: f64) -> u64 {
    (h ^ v.to_bits()).wrapping_mul(K).rotate_left(29)
}

/// What the outlines of a shape depend on; `None` for the kinds that are as quick to make as to look up.
fn key(k: &Kind) -> Option<(u64, usize)> {
    // Three chains side by side: the processor does them at once.
    let (mut a, mut b, mut c, mut n) = (1u64, 2u64, 3u64, 0usize);
    match k {
        Kind::Bezier(cs) => {
            for one in cs {
                a = mix(a, one.nodes.len() as f64 * 2.0 + one.closed as u8 as f64);
                for q in &one.nodes {
                    a = mix(mix(a, q.p.x), q.p.y);
                    b = mix(mix(b, q.hin.x), q.hin.y);
                    c = mix(mix(c, q.hout.x), q.hout.y);
                }
                n += one.nodes.len();
            }
        }
        Kind::Text(t) => {
            for ch in t.text.bytes().chain([0]).chain(t.family.bytes()) {
                a = (a ^ ch as u64).wrapping_mul(K).rotate_left(29);
            }
            for v in [t.size, t.spacing, t.line_spacing, t.bend, t.bend_across, t.bold as u8 as f64, t.italic as u8 as f64, t.align as f64] {
                b = mix(b, v);
            }
            n = 1 << 40;
        }
        Kind::Ellipse { w, h } => {
            a = mix(mix(a, *w), *h);
            n = 1 << 41;
        }
        Kind::Rect { .. } | Kind::Path(_) | Kind::Image(_) => return None,
    }
    let all = [b, c].iter().fold(a, |h, x| (h ^ x).wrapping_mul(K).rotate_left(31));
    Some((all ^ (all >> 32), n))
}

/// The outlines of a shape; `None` when this thread keeps none, or the kind is not worth it.
pub fn of(s: &Shape) -> Option<Rc<Outline>> {
    CACHE.with(|c| {
        if !c.borrow().on {
            return None;
        }
        let key = key(&s.kind)?;
        {
            let mut c = c.borrow_mut();
            if let Some(o) = c.new.get(&key) {
                return Some(o.clone());
            }
            if let Some(o) = c.old.remove(&key) {
                c.points += o.polys.iter().map(|p| p.pts.len()).sum::<usize>();
                c.new.insert(key, o.clone());
                return Some(o);
            }
        }
        let o = Rc::new(Outline { polys: s.local_polys_tol(DEFAULT_FLATTEN_TOL), hull: OnceCell::new() });
        let mut c = c.borrow_mut();
        c.points += o.polys.iter().map(|p| p.pts.len()).sum::<usize>();
        if c.points > MAX_POINTS {
            c.old = std::mem::take(&mut c.new);
            c.points = 0;
        }
        c.new.insert(key, o.clone());
        Some(o)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bezier::Contour;
    use crate::scene::Scene;

    /// With the outlines kept, a shape has the same outlines and the same box as without, after any change of it too.
    #[test]
    fn a_kept_outline_is_that_of_the_shape_as_it_is_now() {
        let mut sc = Scene::default();
        let ids = [
            sc.add(0, Kind::Bezier(vec![Contour::heart(30.0, 20.0), Contour::star(5, 0.4, 10.0, 10.0)]), Xf::rotate_about(0.4, Pt::new(3.0, 5.0))),
            sc.add(0, Kind::Ellipse { w: 12.0, h: 7.0 }, Xf::skew_about(0.5, 0.0, Pt::new(0.0, 0.0))),
            sc.add(0, Kind::Text(crate::text::TextData { text: "Łuk".into(), ..Default::default() }), Xf::translate(4.0, 5.0)),
            sc.add(0, Kind::Rect { w: 4.0, h: 5.0 }, Xf::rotate_about(1.0, Pt::new(0.0, 0.0))),
        ];
        let plain = |sc: &Scene| std::thread::scope(|t| t.spawn(|| sc.shapes.iter().map(|s| (s.polys(), s.bounds())).collect::<Vec<_>>()).join().unwrap());
        enable();
        let same = |sc: &Scene| {
            for (s, (polys, b)) in sc.shapes.iter().zip(plain(sc)) {
                for _ in 0..2 {
                    assert_eq!(s.polys(), polys);
                    let (x, y) = (s.bounds().unwrap(), b.unwrap());
                    assert!([(x.min, y.min), (x.max, y.max)].iter().all(|(p, q)| p.dist(*q) < 1e-9), "{x:?} {y:?}");
                }
            }
        };
        same(&sc);
        for s in &mut sc.shapes {
            s.xf = s.xf.then(Xf::rotate_about(1.1, Pt::new(50.0, 0.0)));
        }
        same(&sc);
        // Changed in place: one node, the words, the size.
        if let Kind::Bezier(cs) = &mut sc.shape_mut(ids[0]).unwrap().kind {
            cs[1].nodes[3].p.x += 25.0;
        }
        if let Kind::Text(t) = &mut sc.shape_mut(ids[2]).unwrap().kind {
            t.text.push('i');
        }
        same(&sc);
        // Bent, and with the same angle the other way: another outline each time.
        for arcs in [(40.0, 0.0), (0.0, 40.0), (40.0, 40.0), (40.0, -40.0)] {
            if let Kind::Text(t) = &mut sc.shape_mut(ids[2]).unwrap().kind {
                (t.bend, t.bend_across) = arcs;
            }
            same(&sc);
        }
        sc.shape_mut(ids[1]).unwrap().kind = Kind::Ellipse { w: 12.0, h: 7.5 };
        same(&sc);
        // More than fits: the older ones go, and are made again when they are asked for.
        for i in 0..60_000 {
            assert!(Shape { kind: Kind::Ellipse { w: 1.0 + i as f64, h: 3.0 }, ..sc.shapes[1].clone() }.bounds().is_some());
        }
        CACHE.with(|c| assert!(c.borrow().new.len() + c.borrow().old.len() < 47_000));
        same(&sc);
    }
}

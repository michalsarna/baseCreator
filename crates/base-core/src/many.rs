//! What [`crate::scene::Scene`] does with many shapes at once, without looking up each of them among all the others.
//!
//! In a module of its own, and never inlined: the same code inside `scene.rs` made the G-code and the preview of every program 10 %
//! slower, which do not even call it (the compiler then lays out `Shape::bounds` in another way).
use crate::geom::{Rect, Xf};
use crate::scene::Shape;
use std::collections::{HashMap, HashSet};

#[inline(never)]
pub(crate) fn bounds_of(shapes: &[Shape], ids: &[u64]) -> Option<Rect> {
    let ids: HashSet<u64> = ids.iter().copied().collect();
    shapes.iter().filter(|s| ids.contains(&s.id)).filter_map(|s| s.bounds()).reduce(Rect::union)
}

#[inline(never)]
pub(crate) fn set_transforms(shapes: &mut [Shape], list: &[(u64, Xf)], new: impl Fn(Xf) -> Xf) {
    let of: HashMap<u64, Xf> = list.iter().copied().collect();
    for s in shapes.iter_mut().filter(|s| !s.locked) {
        if let Some(xf) = of.get(&s.id) {
            s.xf = new(*xf);
        }
    }
}

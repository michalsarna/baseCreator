//! The scene: shapes with their transforms, groups and ids. Knows nothing about layers, machines or jobs;
//! `Shape::layer` is just an index the application gives a meaning to.
use crate::bezier::Contour;
use crate::geom::*;
use crate::image::ImageData;
use crate::text::TextData;
use serde::{Deserialize, Serialize};

/// Default tolerance (millimetres) when curves are flattened to polylines.
pub const DEFAULT_FLATTEN_TOL: f64 = 0.05;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Rect { w: f64, h: f64 },
    Ellipse { w: f64, h: f64 },
    /// Pre-flattened polylines in local coordinates.
    Path(Vec<Polyline>),
    /// Editable Bézier contours in local coordinates.
    Bezier(Vec<Contour>),
    /// A bitmap engraved line by line. Local size is `w` x `h` millimetres.
    Image(ImageData),
    /// Live text, rendered to outlines on demand.
    Text(TextData),
}

/// The outlines of a kind of shape in its own coordinates.
pub(crate) fn contours_of(kind: &Kind) -> Vec<Contour> {
    match kind {
        Kind::Rect { w, h } => vec![Contour::rect(*w, *h)],
        Kind::Ellipse { w, h } => vec![Contour::ellipse(*w, *h)],
        Kind::Path(p) => p.iter().map(Contour::from_polyline).collect(),
        Kind::Bezier(c) => c.clone(),
        Kind::Image(im) => vec![Contour::rect(im.w, im.h)],
        Kind::Text(t) => crate::text::contours(t).as_ref().clone(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub id: u64,
    pub layer: usize,
    pub kind: Kind,
    pub xf: Xf,
    /// Shapes with the same group id move and select together. Grouping never changes the layer. This is the outermost group; the
    /// groups inside it and their names are in `groups_in` (see [`crate::groups`]).
    #[serde(default)]
    pub group: Option<u64>,
    /// Not written when there is nothing in it, so a drawing without groups in groups is saved as before.
    #[serde(default, skip_serializing_if = "crate::groups::GroupsIn::is_empty")]
    pub groups_in: crate::groups::GroupsIn,
    /// A locked shape cannot be moved, edited or deleted; it can still be selected and copied.
    #[serde(default)]
    pub locked: bool,
    /// A nesting area: a rectangle that is only a place to nest other shapes in. It is drawn dashed and never made: no job, preview,
    /// export or plot has it ([`Scene::without_nest_areas`]). Only a `Kind::Rect` is one. Not written when off, so a drawing without
    /// areas is saved as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nest_area: bool,
    /// What the shape was before it was bent into an arc (see [`crate::bend`]). Not written for a shape that is not bent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bent: Option<Box<crate::bend::Bent>>,
}

impl Shape {
    pub fn local_polys(&self) -> Vec<Polyline> {
        self.local_polys_tol(DEFAULT_FLATTEN_TOL)
    }
    /// The outlines with curves flattened to within `tol` millimetres.
    pub fn local_polys_tol(&self, tol: f64) -> Vec<Polyline> {
        match &self.kind {
            Kind::Rect { w, h } => vec![Polyline::new(
                vec![Pt::new(0.0, 0.0), Pt::new(*w, 0.0), Pt::new(*w, *h), Pt::new(0.0, *h)],
                true,
            )],
            Kind::Ellipse { w, h } => {
                let n = 128;
                let pts = (0..n)
                    .map(|i| {
                        let t = i as f64 / n as f64 * std::f64::consts::TAU;
                        Pt::new(w / 2.0 + w / 2.0 * t.cos(), h / 2.0 + h / 2.0 * t.sin())
                    })
                    .collect();
                vec![Polyline::new(pts, true)]
            }
            Kind::Path(p) => p.clone(),
            Kind::Bezier(cs) => cs.iter().map(|c| c.flatten(tol)).collect(),
            Kind::Image(im) => vec![Polyline::new(vec![Pt::new(0.0, 0.0), Pt::new(im.w, 0.0), Pt::new(im.w, im.h), Pt::new(0.0, im.h)], true)],
            Kind::Text(t) => crate::text::contours(t).iter().map(|c| c.flatten(tol)).collect(),
        }
    }
    pub fn polys(&self) -> Vec<Polyline> {
        if let Some(o) = crate::outline_cache::of(self) {
            return o.polys.iter().map(|p| p.transformed(&self.xf)).collect();
        }
        self.polys_tol(DEFAULT_FLATTEN_TOL)
    }
    /// The outlines for a picture zoomed in far: the curves that come into `view` to within `tol` millimetres (a circle too, which
    /// [`Shape::polys`] has in 128 pieces), those out of it as a straight line each.
    pub fn polys_in_view(&self, tol: f64, view: &Rect) -> Vec<Polyline> {
        let fine = |c: &Contour| c.transformed(&self.xf).flatten_in_view(tol, view);
        match &self.kind {
            Kind::Bezier(cs) => cs.iter().map(fine).collect(),
            Kind::Text(t) => crate::text::contours(t).iter().map(fine).collect(),
            Kind::Ellipse { w, h } => {
                let grown = |x: f64, y: f64| x.hypot(y);
                let r = (w.abs() / 2.0 * grown(self.xf.a, self.xf.b)).max(h.abs() / 2.0 * grown(self.xf.c, self.xf.d));
                // The height of the arc over a piece is r (1 - cos(π / n)).
                let n = (std::f64::consts::PI * (r / (2.0 * tol.max(1e-9))).sqrt()).ceil().clamp(128.0, 8192.0) as usize;
                let at = |i: usize| (i as f64 / n as f64 * std::f64::consts::TAU).sin_cos();
                vec![Polyline::new((0..n).map(at).map(|(s, c)| self.xf.apply(Pt::new(w / 2.0 + w / 2.0 * c, h / 2.0 + h / 2.0 * s))).collect(), true)]
            }
            _ => self.polys(),
        }
    }
    pub fn polys_tol(&self, tol: f64) -> Vec<Polyline> {
        self.local_polys_tol(tol).iter().map(|p| p.transformed(&self.xf)).collect()
    }
    pub fn bounds(&self) -> Option<Rect> {
        if let Some(o) = crate::outline_cache::of(self) {
            return o.bounds(&self.xf);
        }
        self.polys().iter().filter_map(|p| p.bounds()).reduce(Rect::union)
    }
    /// Does the shape touch the rectangle (crossing selection)?
    pub fn intersects_rect(&self, r: &Rect) -> bool {
        self.polys().iter().any(|p| p.intersects_rect(r))
    }
    /// Distance from a point to this shape (0 if inside a closed shape).
    pub fn hit_dist(&self, p: Pt) -> f64 {
        let polys = self.polys();
        let inside = polys.iter().filter(|q| q.closed).fold(false, |acc, q| acc ^ q.contains(p));
        if inside {
            return 0.0;
        }
        polys.iter().map(|q| q.dist_to(p)).fold(f64::INFINITY, f64::min)
    }
    /// Contours of this shape in local coordinates, as editable Bézier data.
    pub fn local_contours(&self) -> Vec<Contour> {
        contours_of(&self.kind)
    }
    pub fn is_image(&self) -> bool {
        matches!(self.kind, Kind::Image(_))
    }
    /// Convert into editable Bézier contours, baking the transform into the nodes.
    pub fn to_bezier(&mut self) {
        // A nesting area stays a rectangle: as anything else it could no longer be filled or made a rectangle again.
        if self.nest_area {
            return;
        }
        let xf = self.xf;
        let cs: Vec<Contour> = self.local_contours().iter().map(|c| c.transformed(&xf)).collect();
        let kind = Kind::Bezier(cs);
        self.bent = self.bent_moved(&kind);
        self.kind = kind;
        self.xf = Xf::IDENTITY;
    }
    /// Convert any shape into a generic path (baking the transform in).
    pub fn bake(&mut self) {
        if self.is_image() || self.nest_area {
            return;
        }
        let polys = self.polys();
        self.kind = Kind::Path(polys);
        self.bent = None;
        self.xf = Xf::IDENTITY;
    }
}

/// All shapes of a drawing and the counters that give new shapes and groups their ids.
#[derive(Clone, Debug)]
pub struct Scene {
    pub shapes: Vec<Shape>,
    next_id: u64,
    next_group: u64,
}

impl Default for Scene {
    fn default() -> Self {
        Scene { shapes: vec![], next_id: 1, next_group: 1 }
    }
}

impl Scene {
    /// A scene from saved parts. A group counter of 0 (old files) is read as 1.
    pub fn from_parts(shapes: Vec<Shape>, next_id: u64, next_group: u64) -> Scene {
        Scene { shapes, next_id, next_group }
    }
    /// The counters as saved: next shape id, next group id.
    pub fn counters(&self) -> (u64, u64) {
        (self.next_id, self.next_group)
    }
    /// The shapes that lie at least partly on the work area from (0, 0) to (`w`, `h`), as a scene of their own: what a preview of the
    /// job is made of. What lies wholly beside the work area (a drawing kept there for later) is never in a preview, and a big one
    /// there no longer makes the preview slow.
    pub fn on_area(&self, w: f64, h: f64) -> Scene {
        Scene { shapes: self.shapes.iter().filter(|s| !s.nest_area && Self::lies_on(s, w, h)).cloned().collect(), next_id: self.next_id, next_group: self.next_group }
    }

    /// The scene without its nesting areas: what a job, a preview, an export or a plot is made of. Borrowed when there is none.
    pub fn without_nest_areas(&self) -> std::borrow::Cow<'_, Scene> {
        if !self.shapes.iter().any(|s| s.nest_area) {
            return std::borrow::Cow::Borrowed(self);
        }
        std::borrow::Cow::Owned(Scene { shapes: self.shapes.iter().filter(|s| !s.nest_area).cloned().collect(), next_id: self.next_id, next_group: self.next_group })
    }

    /// Does shape `s` lie at least partly on a work area of `w` x `h`?
    fn lies_on(s: &Shape, w: f64, h: f64) -> bool {
        s.bounds().is_some_and(|b| b.max.x >= 0.0 && b.max.y >= 0.0 && b.min.x <= w && b.min.y <= h)
    }

    /// How many shapes on the layers that are made (`made`) lie wholly beside a work area of `w` x `h` (what [`Scene::on_area`]
    /// leaves out of a job), and how many lie on it but reach beyond its edge (they are in the job).
    pub fn outside_area(&self, w: f64, h: f64, made: impl Fn(usize) -> bool) -> (usize, usize) {
        const HAIR: f64 = 1e-6;
        let (mut off, mut partly) = (0, 0);
        for s in self.shapes.iter().filter(|s| !s.nest_area && made(s.layer)) {
            let Some(b) = s.bounds() else { continue };
            if !Self::lies_on(s, w, h) {
                off += 1;
            } else if b.min.x < -HAIR || b.min.y < -HAIR || b.max.x > w + HAIR || b.max.y > h + HAIR {
                partly += 1;
            }
        }
        (off, partly)
    }
    pub fn add(&mut self, layer: usize, kind: Kind, xf: Xf) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.shapes.push(Shape { id, layer, kind, xf, group: None, groups_in: Default::default(), locked: false, nest_area: false, bent: None });
        id
    }
    pub fn add_shape(&mut self, mut s: Shape) -> u64 {
        s.id = self.next_id;
        self.next_id += 1;
        let id = s.id;
        self.shapes.push(s);
        id
    }
    /// Add all shapes of `other` (new ids, groups kept apart from the existing ones); layers above `max_layer` go on
    /// `max_layer`. Returns the ids of the new shapes.
    pub fn append(&mut self, other: Scene, max_layer: usize) -> Vec<u64> {
        let mut groups = std::collections::HashMap::new();
        let mut ids = vec![];
        for mut s in other.shapes {
            s.layer = s.layer.min(max_layer);
            self.renew_groups(&mut s, &mut groups);
            ids.push(self.add_shape(s));
        }
        ids
    }
    pub fn new_group_id(&mut self) -> u64 {
        self.next_group = self.next_group.max(1);
        let g = self.next_group;
        self.next_group += 1;
        g
    }
    /// All shape ids in the same outermost group as `id` (just `id` when ungrouped).
    pub fn group_of(&self, id: u64) -> Vec<u64> {
        match self.shape(id).and_then(|s| s.group) {
            Some(g) => self.shapes.iter().filter(|s| s.group == Some(g)).map(|s| s.id).collect(),
            None => vec![id],
        }
    }
    pub fn shape(&self, id: u64) -> Option<&Shape> {
        self.shapes.iter().find(|s| s.id == id)
    }
    pub fn shape_mut(&mut self, id: u64) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|s| s.id == id)
    }
    /// Mutable access for editing: `None` when the shape does not exist or is locked.
    pub fn unlocked_mut(&mut self, id: u64) -> Option<&mut Shape> {
        self.shape_mut(id).filter(|s| !s.locked)
    }
    /// The ids in `ids` that may be edited.
    pub fn unlocked_ids(&self, ids: &[u64]) -> Vec<u64> {
        ids.iter().copied().filter(|id| self.shape(*id).is_some_and(|s| !s.locked)).collect()
    }
    pub fn bounds_of(&self, ids: &[u64]) -> Option<Rect> {
        // Looking up each of many shapes goes through all of them every time.
        if ids.len() > 16 {
            let ids: std::collections::HashSet<u64> = ids.iter().copied().collect();
            return self.shapes.iter().filter(|s| ids.contains(&s.id)).filter_map(|s| s.bounds()).reduce(Rect::union);
        }
        ids.iter().filter_map(|i| self.shape(*i)).filter_map(|s| s.bounds()).reduce(Rect::union)
    }
    /// Give the shapes of `list` (with the transforms they had) new transforms, in one pass; locked ones stay.
    pub fn set_transforms(&mut self, list: &[(u64, Xf)], new: impl Fn(Xf) -> Xf) {
        let of: std::collections::HashMap<u64, Xf> = list.iter().copied().collect();
        for s in self.shapes.iter_mut().filter(|s| !s.locked) {
            if let Some(xf) = of.get(&s.id) {
                s.xf = new(*xf);
            }
        }
    }
}

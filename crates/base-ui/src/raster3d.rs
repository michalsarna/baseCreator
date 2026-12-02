//! The picture of an object carved on its faces (see [`crate::view3d::draw_solid`]) made by drawing triangles into a depth buffer, on
//! the processor. The way of the small rasterizer of SolidCraft (`crates/viewport/src/raster.rs`, MIT or Apache-2.0,
//! https://github.com/tangency-labs/solidcraft): z-buffered, smoothly shaded triangles.
//!
//! The object is what no face has cut away, so what is seen of it is made of the surfaces of the faces (each carved by its job) and
//! the sides of the block, each kept only where no other face has cut the material away. Every face is a mesh of its carved surface
//! (a height field over the face); every point of it drawn is first asked whether another face has cut it (then it is not drawn and
//! what is behind it shows). That is the same object the rays of [`crate::view3d::solid_picture_rays`] find, at a fraction of the
//! work: a ray walks through the air of the cuts in small steps, a triangle is drawn once.
use crate::view3d::{P3, Projector, SolidFace, SolidView, shade};
use egui::{Color32, Rect};

/// One point of a mesh: where it is in the space of the picture, and its colour.
#[derive(Clone, Copy)]
pub struct Vert {
    p: P3,
    c: [f32; 3],
}

/// A band of rows of the picture being drawn (rows `y0` to `y0 + h`): colour and depth (along the view, smaller is nearer) of every
/// pixel. The bands are drawn at once on all the cores, each with all the triangles.
struct Canvas<'a> {
    w: usize,
    h: usize,
    y0: usize,
    px: &'a mut [Color32],
    depth: Vec<f32>,
}

impl Canvas<'_> {
    /// Draw the triangle `a b c`; `keep` says for a point of it (in the space of the picture) whether it is material, and is asked only
    /// for points nearer than what is drawn already.
    fn triangle(&mut self, v: &[Vert; 3], s: &[[f32; 3]; 3], keep: &dyn Fn(P3) -> bool) {
        let (x0, x1) = (s.iter().map(|p| p[0]).fold(f32::MAX, f32::min), s.iter().map(|p| p[0]).fold(f32::MIN, f32::max));
        let (y0, y1) = (s.iter().map(|p| p[1]).fold(f32::MAX, f32::min), s.iter().map(|p| p[1]).fold(f32::MIN, f32::max));
        let (top, bottom) = (self.y0 as f32, (self.y0 + self.h) as f32);
        if x1 < 0.0 || y1 < top || x0 >= self.w as f32 || y0 >= bottom {
            return;
        }
        let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[2][0] - s[0][0]) * (s[1][1] - s[0][1]);
        if area.abs() < 1e-9 {
            return;
        }
        // The centres of the pixels inside the triangle.
        let (ix0, ix1) = ((x0 - 0.5).ceil().max(0.0) as usize, ((x1 - 0.5).floor() as isize).min(self.w as isize - 1));
        let (iy0, iy1) = ((y0 - 0.5).ceil().max(top) as usize, ((y1 - 0.5).floor() as isize).min(bottom as isize - 1));
        if ix1 < 0 || iy1 < 0 {
            return;
        }
        for j in iy0..=iy1 as usize {
            let y = j as f32 + 0.5;
            for i in ix0..=ix1 as usize {
                let x = i as f32 + 0.5;
                let w0 = ((s[1][0] - x) * (s[2][1] - y) - (s[2][0] - x) * (s[1][1] - y)) / area;
                let w1 = ((s[2][0] - x) * (s[0][1] - y) - (s[0][0] - x) * (s[2][1] - y)) / area;
                let w2 = 1.0 - w0 - w1;
                // A little over the edges, so that two triangles that share an edge leave no gap between them.
                if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                    continue;
                }
                let z = w0 * s[0][2] + w1 * s[1][2] + w2 * s[2][2];
                let k = (j - self.y0) * self.w + i;
                if z >= self.depth[k] {
                    continue;
                }
                let (w0, w1, w2) = (w0 as f64, w1 as f64, w2 as f64);
                let p = [0, 1, 2].map(|d| w0 * v[0].p[d] + w1 * v[1].p[d] + w2 * v[2].p[d]);
                if !keep(p) {
                    continue;
                }
                self.depth[k] = z;
                let c = [0, 1, 2].map(|d| (w0 as f32 * v[0].c[d] + w1 as f32 * v[1].c[d] + w2 as f32 * v[2].c[d]).round().clamp(0.0, 255.0) as u8);
                self.px[k] = Color32::from_rgb(c[0], c[1], c[2]);
            }
        }
    }
}

/// What a triangle of the object is part of: a side of the block (`None`) or the carved surface of face `Some(g)`.
pub type Part = Option<usize>;

/// The faces of an object, with how deep each is cut at most (asked once: a carving finds it by looking at all its points).
pub struct Cuts<'a> {
    pub faces: &'a [SolidFace<'a>],
    pub deepest: Vec<f64>,
}

impl<'a> Cuts<'a> {
    pub fn of(faces: &'a [SolidFace<'a>]) -> Cuts<'a> {
        Cuts { faces, deepest: faces.iter().map(|f| f.carved.map_or(0.0, |c| c.deepest())).collect() }
    }
}

/// Whether face `g` has cut the material away at `p` (a point of the space of the picture), as the rays ask it.
pub fn cut_by(cuts: &Cuts, g: usize, p: P3) -> bool {
    let f = &cuts.faces[g];
    let Some(c) = f.carved else { return false };
    let q = f.to_view.back(p);
    let under = -q[2];
    if under > cuts.deepest[g] + 0.02 || q[0] < 0.0 || q[1] < 0.0 || q[0] > f.size[0] || q[1] > f.size[1] {
        return false;
    }
    let cut = c.depth_at(q[0], q[1]);
    under < cut - 1e-6 || cut >= f.depth - 0.01
}

/// Whether the point `p` of a triangle of `part` is material: a point of a side where no face has cut, a point of the surface of a
/// face where no other face has cut and that is not cut through.
pub fn material(cuts: &Cuts, part: Part, p: P3) -> bool {
    let n = cuts.faces.len();
    match part {
        None => (0..n).all(|g| !cut_by(cuts, g, p)),
        Some(g) => {
            let f = &cuts.faces[g];
            let q = f.to_view.back(p);
            if f.carved.is_some_and(|c| c.depth_at(q[0], q[1]) >= f.depth - 0.01) && -q[2] >= f.depth - 0.02 {
                return false;
            }
            (0..n).filter(|h| *h != g).all(|h| !cut_by(cuts, h, p))
        }
    }
}

/// The colour of a surface turned to `n` (in the space of the picture), `deep` (0 to 1) down in the object.
fn tint(colour: [u8; 3], n: P3, deep: f64) -> [f32; 3] {
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-12);
    let lit = 0.4 + 0.6 * ((n[0] * crate::view3d::LIGHT[0] + n[1] * crate::view3d::LIGHT[1] + n[2] * crate::view3d::LIGHT[2]) / len).max(0.0);
    let c = shade(colour, (lit * (1.0 - 0.25 * deep.clamp(0.0, 1.0))) as f32);
    [c.r() as f32, c.g() as f32, c.b() as f32]
}

/// The object as meshes: points (with their colours, 0 to 255) and triangles of them, each triangle with the part it is of. The
/// light comes from a fixed side of the object, so the mesh does not change when the view turns.
pub struct SolidMesh {
    pub verts: Vec<Vert>,
    pub tris: Vec<([u32; 3], Part)>,
}

impl Vert {
    pub fn pos(&self) -> P3 {
        self.p
    }
    pub fn colour(&self) -> [f32; 3] {
        self.c
    }
}

/// The meshes of `solid`: the sides of its block (only those `facing` says are seen, all of them when it is `None`) and the carved
/// surface of every face, a point of it every `step(face)` millimetres.
pub fn solid_mesh(solid: &SolidView, step: &dyn Fn(&dyn crate::view3d::Carved) -> f64, facing: Option<&Projector>) -> SolidMesh {
    let faces = &solid.faces;
    let colour = solid.colour;
    let mut m = SolidMesh { verts: vec![], tris: vec![] };
    let shown = &faces[solid.shown];
    let (lo, hi) = ([0.0, 0.0, -shown.depth], [shown.size[0], shown.size[1], 0.0]);
    for axis in 0..3 {
        for (end, sign) in [(lo[axis], -1.0), (hi[axis], 1.0)] {
            let mut n = [0.0; 3];
            n[axis] = sign;
            // Only the sides turned to the eye are seen.
            if facing.is_some_and(|pj| pj.facing(n) <= 0.0) {
                continue;
            }
            let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
            let c = tint(colour, n, 0.0);
            let base = m.verts.len() as u32;
            for (u, v) in [(lo[a], lo[b]), (hi[a], lo[b]), (hi[a], hi[b]), (lo[a], hi[b])] {
                let mut p = [0.0; 3];
                p[axis] = end;
                p[a] = u;
                p[b] = v;
                m.verts.push(Vert { p, c });
            }
            m.tris.push(([base, base + 1, base + 2], None));
            m.tris.push(([base, base + 2, base + 3], None));
        }
    }
    // The carved surface of every face. A point cut through the whole depth is a hole: the surface goes down to the far side there,
    // and that part is not drawn (`material`).
    for (g, f) in faces.iter().enumerate() {
        let Some(c) = f.carved else { continue };
        let step = step(c);
        let (cols, rows) = (((f.size[0] / step).ceil() as usize).max(1) + 1, ((f.size[1] / step).ceil() as usize).max(1) + 1);
        let (sx, sy) = (f.size[0] / (cols - 1) as f64, f.size[1] / (rows - 1) as f64);
        let e = c.step();
        let depth = |x: f64, y: f64| c.depth_at(x, y).min(f.depth);
        let zs: Vec<f64> = (0..rows * cols).map(|k| depth((k % cols) as f64 * sx, (k / cols) as f64 * sy)).collect();
        let base = m.verts.len() as u32;
        // Only the points of the cells with a cut in them get a place in the mesh (the rest of the face is its side of the block).
        let cut_cell = |r: usize, col: usize| [r * cols + col, r * cols + col + 1, (r + 1) * cols + col, (r + 1) * cols + col + 1].iter().any(|k| zs[*k] > 1e-9);
        let mut index = vec![u32::MAX; rows * cols];
        for r in 0..rows - 1 {
            for col in 0..cols - 1 {
                if !cut_cell(r, col) {
                    continue;
                }
                let ks = [r * cols + col, r * cols + col + 1, (r + 1) * cols + col, (r + 1) * cols + col + 1];
                for k in ks {
                    if index[k] == u32::MAX {
                        let (x, y) = ((k % cols) as f64 * sx, (k / cols) as f64 * sy);
                        let z = -zs[k];
                        let dzdx = -(depth(x + e, y) - depth(x - e, y)) / (2.0 * e);
                        let dzdy = -(depth(x, y + e) - depth(x, y - e)) / (2.0 * e);
                        let n = f.to_view.dir([-dzdx, -dzdy, 1.0]);
                        index[k] = m.verts.len() as u32;
                        m.verts.push(Vert { p: f.to_view.apply([x, y, z]), c: tint(colour, n, -z / f.depth.max(0.1)) });
                    }
                }
                let [a, b, c2, d] = ks.map(|k| index[k]);
                m.tris.push(([a, b, d], Some(g)));
                m.tris.push(([a, d, c2], Some(g)));
            }
        }
        let _ = base;
    }
    m
}

/// The picture of the object (as [`crate::view3d::solid_picture_rays`]): `iw` × `ih` pixels over `rect`, `s` pixels a point. `detail`
/// makes the meshes of the faces finer (1 = a point of the mesh for every point of the grid of the carving, or every pixel when that
/// is coarser).
pub fn solid_picture_raster(pj: &Projector, solid: &SolidView, rect: Rect, s: f32, iw: usize, ih: usize, detail: f64) -> egui::ColorImage {
    let f3 = |v: [f32; 3]| [v[0] as f64, v[1] as f64, v[2] as f64];
    let (right, up, eye, target) = (f3(pj.right), f3(pj.up), f3(pj.eye), f3(pj.target));
    let (scale, cx, cy) = (pj.scale as f64, pj.centre.x as f64, pj.centre.y as f64);
    let (s64, rx, ry) = (s as f64, rect.min.x as f64, rect.min.y as f64);
    let to_px = move |p: P3| -> [f32; 3] {
        let d = [p[0] - target[0], p[1] - target[1], p[2] - target[2]];
        let dot = |a: &P3| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
        [((cx + dot(&right) * scale - rx) * s64) as f32, ((cy - dot(&up) * scale - ry) * s64) as f32, -dot(&eye) as f32]
    };
    // A millimetre of the object is this many pixels: a mesh finer than a pixel is no better.
    let px_per_mm = (scale * s64).max(1e-6);
    let mesh = solid_mesh(solid, &|c| (c.step() / detail.clamp(0.1, 4.0)).max(1.0 / px_per_mm), Some(pj));
    let on_screen: Vec<[f32; 3]> = mesh.verts.iter().map(|v| to_px(v.p)).collect();
    let cuts = Cuts::of(&solid.faces);
    let mut px = vec![Color32::TRANSPARENT; iw * ih];
    let band = ih.div_ceil(4 * std::thread::available_parallelism().map_or(1, |n| n.get())).max(8);
    {
        use rayon::prelude::*;
        px.par_chunks_mut(band * iw.max(1)).enumerate().for_each(|(b, rows)| {
            let h = rows.len() / iw.max(1);
            let mut cv = Canvas { w: iw, h, y0: b * band, px: rows, depth: vec![f32::INFINITY; h * iw] };
            for (t, part) in &mesh.tris {
                let v = t.map(|i| mesh.verts[i as usize]);
                let s = t.map(|i| on_screen[i as usize]);
                cv.triangle(&v, &s, &|p| material(&cuts, *part, p));
            }
        });
    }
    egui::ColorImage::new([iw, ih], px)
}

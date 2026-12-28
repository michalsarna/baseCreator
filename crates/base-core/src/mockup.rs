//! A preview of the drawing on a product (the mockup of a plugin): a script draws the pieces of the product (the panels: the front and
//! the back of a T-shirt, a sleeve, …) in true millimetres, and the objects of the drawing are put on them. Where every object is put is
//! a section of the project (`mockup`), so it comes back with the file; it never moves the objects on the work area.
use crate::geom::{Polyline, Pt, Rect, Xf};
use crate::scene::Scene;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MOCKUP_SECTION: &str = "mockup";
/// The room between two panels in the picture, in mm.
pub const GAP: f64 = 60.0;
/// The least and the most an object may be scaled on a product.
pub const MIN_SCALE: f64 = 0.05;
pub const MAX_SCALE: f64 = 20.0;

/// A colour: red, green, blue, opacity.
pub type Rgba = [u8; 4];

/// `#rgb`, `#rrggbb` or `#rrggbbaa`.
pub fn parse_colour(s: &str) -> Option<Rgba> {
    let h = s.trim().strip_prefix('#')?;
    if !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    match h.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(&h[i..i + 1], 16).ok().map(|v| v * 17);
            Some([d(0)?, d(1)?, d(2)?, 255])
        }
        6 => Some([byte(0)?, byte(2)?, byte(4)?, 255]),
        8 => Some([byte(0)?, byte(2)?, byte(4)?, byte(6)?]),
        _ => None,
    }
}

/// `#rrggbb`, with the opacity (`#rrggbbaa`) only when it is not full.
pub fn hex(c: Rgba) -> String {
    if c[3] == 255 {
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])
    }
}

/// The colour made lighter (`k` > 0, 1 is white) or darker (`k` < 0, -1 is black).
pub fn shade(c: Rgba, k: f64) -> Rgba {
    let k = k.clamp(-1.0, 1.0);
    let t = |v: u8| -> u8 {
        let v = v as f64;
        (if k >= 0.0 { v + (255.0 - v) * k } else { v * (1.0 + k) }).round().clamp(0.0, 255.0) as u8
    };
    [t(c[0]), t(c[1]), t(c[2]), c[3]]
}

/// How light a colour looks, 0 (black) to 1 (white).
pub fn lightness(c: Rgba) -> f64 {
    (0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64) / 255.0
}

/// The colour of objects that have none of their own: black on a light product, white on a dark one.
pub fn ink_for(product: Rgba) -> Rgba {
    if lightness(product) > 0.5 {
        [24, 24, 24, 255]
    } else {
        [245, 245, 245, 255]
    }
}

/// Lines of the drawing of a product, with how they are painted.
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub polys: Vec<Polyline>,
    /// The closed lines are filled (even-odd: a hole stays a hole).
    pub fill: Option<Rgba>,
    pub stroke: Option<Rgba>,
    /// The width of the stroke, mm.
    pub width: f64,
    /// The length of the dashes of a dashed stroke (stitches), mm; 0 is a whole line.
    pub dash: f64,
}

/// A dimension: the length from `a` to `b`, drawn `offset` mm beside the line (to the left of the way from `a` to `b`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dim {
    pub a: Pt,
    pub b: Pt,
    pub offset: f64,
}

/// A piece of a product, in its own millimetres (Y down).
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub id: String,
    pub name: String,
    /// Drawn under the objects.
    pub under: Vec<Paint>,
    /// Drawn over them (seams, a zip, the edge of a pocket).
    pub over: Vec<Paint>,
    /// Where objects may be put: an object whose middle is dropped inside belongs to this panel.
    pub area: Polyline,
    /// The point the objects are measured from (and where new ones are put).
    pub anchor: Pt,
    pub dims: Vec<Dim>,
}

impl Panel {
    /// Everything that is drawn of the panel.
    pub fn bounds(&self) -> Rect {
        let mut b = self.area.bounds().unwrap_or(Rect { min: self.anchor, max: self.anchor });
        for p in self.under.iter().chain(&self.over) {
            for l in &p.polys {
                if let Some(r) = l.bounds() {
                    b = b.union(r.inflate(p.width / 2.0));
                }
            }
        }
        for d in &self.dims {
            let (n, _) = dim_side(d);
            for q in [d.a, d.b] {
                let o = Pt::new(q.x + n.x * d.offset, q.y + n.y * d.offset);
                b = b.union(Rect { min: o, max: o });
            }
        }
        b
    }
}

/// The unit normal of a dimension (the side its line is drawn on) and its length.
pub fn dim_side(d: &Dim) -> (Pt, f64) {
    let (dx, dy) = (d.b.x - d.a.x, d.b.y - d.a.y);
    let len = dx.hypot(dy);
    if len < 1e-9 {
        return (Pt::new(0.0, -1.0), 0.0);
    }
    (Pt::new(dy / len, -dx / len), len)
}

/// What the script of a mockup drew.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mockup {
    pub panels: Vec<Panel>,
    pub warnings: Vec<String>,
}

impl Mockup {
    /// Where the local origin of every panel is in the picture: the panels in a row, `GAP` apart, their y = 0 on one line (the
    /// script chooses what lines up: the shoulders of a garment).
    pub fn layout(&self) -> Vec<Pt> {
        let mut x = 0.0;
        self.panels
            .iter()
            .map(|p| {
                let b = p.bounds();
                let at = Pt::new(x - b.min.x, 0.0);
                x += b.width() + GAP;
                at
            })
            .collect()
    }

    /// The whole picture, in its millimetres.
    pub fn picture_bounds(&self) -> Option<Rect> {
        self.layout().iter().zip(&self.panels).map(|(o, p)| {
            let b = p.bounds();
            Rect { min: Pt::new(b.min.x + o.x, b.min.y + o.y), max: Pt::new(b.max.x + o.x, b.max.y + o.y) }
        }).reduce(Rect::union)
    }

    /// The panel (its index) whose area holds the point of the picture `p`.
    pub fn panel_at(&self, p: Pt) -> Option<usize> {
        let at = self.layout();
        self.panels.iter().zip(&at).position(|(pan, o)| pan.area.pts.len() >= 3 && pan.area.contains(Pt::new(p.x - o.x, p.y - o.y)))
    }
}

/// An object of the drawing as the mockup knows it: a group, or a shape that is in none.
#[derive(Clone, Debug, PartialEq)]
pub struct Obj {
    /// `g<group id>` or `s<shape id>`: the same in the next session (the ids are saved with the drawing).
    pub key: String,
    pub ids: Vec<u64>,
    /// Its box on the work area.
    pub bounds: Rect,
}

/// The objects of the drawing, in the order of the drawing.
pub fn objects(scene: &Scene) -> Vec<Obj> {
    // A nesting area is only a place to nest shapes in: never written out.
    let scene = &*scene.without_nest_areas();
    let mut out: Vec<Obj> = vec![];
    for s in &scene.shapes {
        let key = match s.group {
            Some(g) => format!("g{g}"),
            None => format!("s{}", s.id),
        };
        let Some(b) = s.bounds() else { continue };
        match out.iter_mut().find(|o| o.key == key) {
            Some(o) => {
                o.ids.push(s.id);
                o.bounds = o.bounds.union(b);
            }
            None => out.push(Obj { key, ids: vec![s.id], bounds: b }),
        }
    }
    out
}

/// Where an object is on the product.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    /// The id of the panel.
    pub panel: String,
    /// The middle of the object from the anchor of the panel, mm.
    pub dx: f64,
    pub dy: f64,
    #[serde(default = "one")]
    pub scale: f64,
    /// Degrees, clockwise on the screen.
    #[serde(default)]
    pub angle: f64,
    /// `#rrggbb`; none: the colour of the objects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
}

fn one() -> f64 {
    1.0
}

fn white() -> String {
    "#ffffff".into()
}

/// The section of the project: the product, its form, its colour, and where every object is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MockupState {
    /// `plugin id/mockup id`.
    pub mockup: String,
    #[serde(default)]
    pub values: serde_json::Map<String, serde_json::Value>,
    /// The colour of the product.
    #[serde(default = "white")]
    pub colour: String,
    /// The colour of objects that have none of their own; none: black or white, whichever shows on the product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ink: Option<String>,
    /// The objects turned over left to right, as a drawing cut mirrored (for a heat press) comes out on the product. On in a new
    /// preview; a section saved before there was this choice stays as it was arranged.
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub objects: BTreeMap<String, Placed>,
}

impl MockupState {
    pub fn new(mockup: &str) -> MockupState {
        MockupState { mockup: mockup.to_string(), values: Default::default(), colour: white(), ink: None, mirror: true, objects: BTreeMap::new() }
    }

    pub fn product_colour(&self) -> Rgba {
        parse_colour(&self.colour).map(|c| [c[0], c[1], c[2], 255]).unwrap_or([255, 255, 255, 255])
    }

    /// The colour an object is shown in.
    pub fn colour_of(&self, key: &str) -> Rgba {
        let own = self.objects.get(key).and_then(|p| p.colour.as_deref()).and_then(parse_colour);
        own.or_else(|| self.ink.as_deref().and_then(parse_colour)).unwrap_or_else(|| ink_for(self.product_colour()))
    }

    /// Turn the mirror image on or off. The objects of a panel are turned over together, about their common middle: a word made of
    /// separate letters still reads, and the whole stays where it was put.
    pub fn set_mirror(&mut self, on: bool, objs: &[Obj]) {
        if self.mirror == on {
            return;
        }
        let mirror = self.mirror;
        let mut spans: BTreeMap<String, (f64, f64)> = BTreeMap::new();
        for (o, p) in objs.iter().filter_map(|o| self.objects.get(&o.key).map(|p| (o, p))) {
            let xf = object_xf(&o.bounds, p, Pt::new(0.0, 0.0), mirror);
            let (a, b) = (o.bounds.min, o.bounds.max);
            for q in [a, Pt::new(b.x, a.y), b, Pt::new(a.x, b.y)] {
                let x = xf.apply(q).x;
                let s = spans.entry(p.panel.clone()).or_insert((x, x));
                *s = (s.0.min(x), s.1.max(x));
            }
        }
        for p in self.objects.values_mut() {
            if let Some((lo, hi)) = spans.get(&p.panel) {
                p.dx = lo + hi - p.dx;
                p.angle = -p.angle;
            }
        }
        self.mirror = on;
    }

    /// Objects that are new in the drawing are put on the first panel, as they lie on the work area to one another (in the mirror
    /// image: turned over), their middle at its anchor; objects that are gone from the drawing are forgotten. True when something changed.
    pub fn follow(&mut self, objs: &[Obj], mockup: &Mockup) -> bool {
        let before = self.objects.len();
        self.objects.retain(|k, _| objs.iter().any(|o| o.key == *k));
        let mut changed = self.objects.len() != before;
        let new: Vec<&Obj> = objs.iter().filter(|o| !self.objects.contains_key(&o.key)).collect();
        let Some(first) = mockup.panels.first() else { return changed };
        let Some(all) = new.iter().map(|o| o.bounds).reduce(Rect::union) else { return changed };
        let c = all.center();
        for o in new {
            let m = o.bounds.center();
            let dx = if self.mirror { c.x - m.x } else { m.x - c.x };
            self.objects.insert(o.key.clone(), Placed { panel: first.id.clone(), dx, dy: m.y - c.y, scale: 1.0, angle: 0.0, colour: None });
            changed = true;
        }
        changed
    }
}

/// The transform from the place of an object on the work area to the picture of its panel: its middle goes to the anchor plus the
/// offset, turned over left to right (`mirror`), scaled and turned about it.
pub fn object_xf(bounds: &Rect, p: &Placed, anchor: Pt, mirror: bool) -> Xf {
    let m = bounds.center();
    let s = p.scale.clamp(MIN_SCALE, MAX_SCALE);
    Xf::translate(-m.x, -m.y).then(Xf::scale(if mirror { -s } else { s }, s)).then(Xf::rotate(p.angle.to_radians())).then(Xf::translate(anchor.x + p.dx, anchor.y + p.dy))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Kind;

    fn square(x: f64, y: f64, w: f64) -> Polyline {
        Polyline::new(vec![Pt::new(x, y), Pt::new(x + w, y), Pt::new(x + w, y + w), Pt::new(x, y + w)], true)
    }

    fn panel(id: &str, w: f64) -> Panel {
        Panel { id: id.into(), name: id.into(), under: vec![], over: vec![], area: square(0.0, 0.0, w), anchor: Pt::new(w / 2.0, w / 2.0), dims: vec![] }
    }

    #[test]
    fn colours_are_read_and_written() {
        assert_eq!(parse_colour("#fff"), Some([255, 255, 255, 255]));
        assert_eq!(parse_colour("#12ab34"), Some([0x12, 0xab, 0x34, 255]));
        assert_eq!(parse_colour("#12ab3480"), Some([0x12, 0xab, 0x34, 0x80]));
        assert_eq!(parse_colour("12ab34"), None);
        assert_eq!(parse_colour("#12ab3"), None);
        assert_eq!(hex([0x12, 0xab, 0x34, 255]), "#12ab34");
        assert_eq!(shade([100, 100, 100, 255], -1.0), [0, 0, 0, 255]);
        assert_eq!(shade([100, 100, 100, 255], 1.0), [255, 255, 255, 255]);
        assert_eq!(ink_for([255, 255, 255, 255])[0], 24);
        assert_eq!(ink_for([20, 30, 60, 255])[0], 245);
    }

    #[test]
    fn panels_are_put_in_a_row_with_their_origins_in_a_line() {
        let mut b = panel("back", 100.0);
        b.area = square(-50.0, 10.0, 100.0);
        let m = Mockup { panels: vec![panel("front", 200.0), b], warnings: vec![] };
        let at = m.layout();
        assert_eq!(at[0], Pt::new(0.0, 0.0));
        assert_eq!(at[1], Pt::new(200.0 + GAP + 50.0, 0.0));
        assert_eq!(m.panel_at(Pt::new(100.0, 100.0)), Some(0));
        assert_eq!(m.panel_at(Pt::new(200.0 + GAP + 10.0, 50.0)), Some(1));
        assert_eq!(m.panel_at(Pt::new(200.0 + GAP + 10.0, 5.0)), None);
        assert_eq!(m.panel_at(Pt::new(200.0 + GAP / 2.0, 50.0)), None);
    }

    #[test]
    fn new_objects_go_to_the_first_panel_as_they_lie_and_gone_ones_are_forgotten() {
        let mut scene = Scene::default();
        let a = scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
        let b = scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(30.0, 0.0));
        let m = Mockup { panels: vec![panel("front", 200.0)], warnings: vec![] };
        let mut st = MockupState { mirror: false, ..MockupState::new("p/m") };
        assert!(st.follow(&objects(&scene), &m));
        let (pa, pb) = (&st.objects[&format!("s{a}")], &st.objects[&format!("s{b}")]);
        assert_eq!((pa.panel.as_str(), pa.dx, pa.dy), ("front", -15.0, 0.0));
        assert_eq!((pb.dx, pb.dy), (15.0, 0.0));
        assert!(!st.follow(&objects(&scene), &m));
        scene.shapes.retain(|s| s.id != a);
        assert!(st.follow(&objects(&scene), &m));
        assert_eq!(st.objects.len(), 1);
        // Its middle goes to the anchor plus the offset.
        let xf = object_xf(&objects(&scene)[0].bounds, &st.objects[&format!("s{b}")], Pt::new(100.0, 100.0), false);
        let p = xf.apply(Pt::new(35.0, 5.0));
        assert!((p.x - 115.0).abs() < 1e-9 && (p.y - 100.0).abs() < 1e-9);
    }

    /// The mirror image is on in a new preview: the whole drawing is turned over, not every object at its own place. Switched off and
    /// on again everything is where it was; a section without the choice (an older project) is not mirrored.
    #[test]
    fn the_mirror_image_turns_the_whole_drawing_over() {
        let mut scene = Scene::default();
        scene.add(0, Kind::Rect { w: 10.0, h: 10.0 }, Xf::translate(0.0, 0.0));
        scene.add(0, Kind::Rect { w: 30.0, h: 10.0 }, Xf::translate(20.0, 5.0));
        let objs = objects(&scene);
        let m = Mockup { panels: vec![panel("front", 200.0)], warnings: vec![] };
        let mut st = MockupState::new("p/m");
        assert!(st.mirror);
        st.follow(&objs, &m);
        let anchor = Pt::new(100.0, 100.0);
        let place = |st: &MockupState, i: usize, p: Pt| object_xf(&objs[i].bounds, &st.objects[&objs[i].key], anchor, st.mirror).apply(p);
        let near = |a: Pt, x: f64, y: f64| (a.x - x).abs() < 1e-9 && (a.y - y).abs() < 1e-9;
        // The drawing is 50 wide: its left edge comes to the right, 25 from the anchor, and its right edge to the left.
        assert!(near(place(&st, 0, Pt::new(0.0, 0.0)), 125.0, 92.5));
        assert!(near(place(&st, 1, Pt::new(50.0, 5.0)), 75.0, 97.5));
        // Moved, turned and scaled: turned over as a whole, every point goes to the other side of the same middle.
        for (k, (dx, angle, scale)) in objs.iter().zip([(12.0, 30.0, 2.0), (-20.0, -45.0, 0.5)]) {
            let p = st.objects.get_mut(&k.key).unwrap();
            (p.dx, p.angle, p.scale) = (p.dx + dx, angle, scale);
        }
        let on = st.clone();
        st.set_mirror(false, &objs);
        let points = [(0, Pt::new(0.0, 0.0)), (0, Pt::new(10.0, 3.0)), (1, Pt::new(50.0, 5.0)), (1, Pt::new(22.0, 9.0))];
        let sums: Vec<f64> = points.iter().map(|(i, p)| place(&on, *i, *p).x + place(&st, *i, *p).x).collect();
        assert!(sums.iter().all(|s| (s - sums[0]).abs() < 1e-9), "{sums:?}");
        assert!(points.iter().all(|(i, p)| (place(&on, *i, *p).y - place(&st, *i, *p).y).abs() < 1e-9));
        st.set_mirror(true, &objs);
        assert!(objs.iter().all(|o| (st.objects[&o.key].dx - on.objects[&o.key].dx).abs() < 1e-9 && st.objects[&o.key].angle == on.objects[&o.key].angle));
        let old: MockupState = serde_json::from_str(r#"{"mockup":"p/m"}"#).unwrap();
        assert!(!old.mirror);
    }

    #[test]
    fn a_group_is_one_object_and_the_section_reads_back() {
        let mut scene = Scene::default();
        let g = scene.new_group_id();
        for x in [0.0, 20.0] {
            let id = scene.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(x, 0.0));
            scene.shape_mut(id).unwrap().group = Some(g);
        }
        let objs = objects(&scene);
        assert_eq!(objs.len(), 1);
        assert_eq!(objs[0].key, format!("g{g}"));
        let mut st = MockupState::new("garments/garment");
        st.follow(&objs, &Mockup { panels: vec![panel("front", 100.0)], warnings: vec![] });
        st.objects.values_mut().for_each(|p| p.colour = Some("#ff0000".into()));
        let v = serde_json::to_value(&st).unwrap();
        let back: MockupState = serde_json::from_value(v).unwrap();
        assert_eq!(back, st);
        assert_eq!(back.colour_of(&objs[0].key), [255, 0, 0, 255]);
        assert_eq!(back.colour_of("nothing"), ink_for([255, 255, 255, 255]));
    }
}

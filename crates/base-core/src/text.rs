//! Text to outlines: glyph shapes from system fonts (plus a bundled fallback) as editable Bézier contours.
//! Layout is simple left-to-right with advance widths; complex scripts (Devanagari, Arabic) are not shaped.
use crate::bezier::{Contour, Node};
use crate::fake_style::{Fake, BOLD, SLANT};
use crate::geom::Pt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use usvg::fontdb;

/// Family name of the font bundled with the program, used when nothing else matches.
pub const DEFAULT_FAMILY: &str = "Noto Sans";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextData {
    pub text: String,
    pub family: String,
    /// Em size in millimetres.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    /// Extra space after each glyph, as a fraction of the size.
    pub spacing: f64,
    /// Line distance as a multiple of the size.
    pub line_spacing: f64,
    /// 0 = left, 1 = centre, 2 = right.
    pub align: u8,
    /// The text bent into an arc of this many degrees: above 0 an arch, below 0 a smile (see [`crate::bend`]). Not written for a
    /// straight text, so it is saved as before.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bend: f64,
    /// The second arc, left–right: above 0 the middle goes to the right, below 0 to the left (degrees). Not written when there is none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bend_across: f64,
}

impl TextData {
    /// Both arcs of the text.
    pub fn arcs(&self) -> crate::bend::Arcs {
        crate::bend::Arcs { up: self.bend, side: self.bend_across }
    }

    /// The way its arcs bend the text; `None` when it is straight.
    pub(crate) fn bends(&self) -> Option<crate::bend::Bends> {
        if self.arcs().is_straight() {
            return None;
        }
        let (b, line) = straight_box(self)?;
        Some(crate::bend::Bends::new(&b, line, self.arcs()))
    }
}

pub(crate) fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

impl Default for TextData {
    fn default() -> Self {
        TextData { text: "Text".into(), family: DEFAULT_FAMILY.into(), size: 10.0, bold: false, italic: false, spacing: 0.0, line_spacing: 1.2, align: 0, bend: 0.0, bend_across: 0.0 }
    }
}

fn db() -> &'static fontdb::Database {
    static DB: OnceLock<fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        // The fonts of the application itself come first so text always works, even without system fonts.
        db.load_font_data(include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf").to_vec());
        db.load_font_data(include_bytes!("../../../assets/fonts/NotoSansMono-Regular.ttf").to_vec());
        db.load_font_data(include_bytes!("../../../assets/fonts/NotoSansSC-Regular.otf").to_vec());
        db.load_font_data(include_bytes!("../../../assets/fonts/NotoSansDevanagari-Regular.ttf").to_vec());
        db.load_system_fonts();
        db
    })
}

/// Start loading the system fonts in the background so the first text object is instant.
pub fn preload() {
    std::thread::spawn(|| {
        let _ = db();
    });
}

/// Sorted, de-duplicated family names available for text.
pub fn families() -> Vec<String> {
    let mut v: Vec<String> = db().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).filter(|n| !n.starts_with('.')).collect();
    v.sort_by_key(|s| s.to_lowercase());
    v.dedup();
    v
}

/// The face of `name` closest to the weight and style asked for. A face counts when the family is its first name (the one the
/// list of fonts shows): a font of ornaments may give a text family as its second name, and it has no letters.
fn face_of(name: &str, bold: bool, italic: bool) -> Option<fontdb::ID> {
    let db = db();
    let weight = if bold { 700i32 } else { 400 };
    let own = db
        .faces()
        .filter(|f| f.families.first().is_some_and(|(n, _)| n == name))
        .min_by_key(|f| ((f.style != fontdb::Style::Normal) != italic, f.stretch != fontdb::Stretch::Normal, (f.weight.0 as i32 - weight).abs()))
        .map(|f| f.id);
    own.or_else(|| {
        db.query(&fontdb::Query {
            families: &[fontdb::Family::Name(name)],
            weight: if bold { fontdb::Weight::BOLD } else { fontdb::Weight::NORMAL },
            stretch: fontdb::Stretch::Normal,
            style: if italic { fontdb::Style::Italic } else { fontdb::Style::Normal },
        })
    })
}

fn find_face(t: &TextData) -> Option<fontdb::ID> {
    face_of(&t.family, t.bold, t.italic).or_else(|| face_of(DEFAULT_FAMILY, t.bold, t.italic))
}

/// The fonts of the program, in the order they are asked for a letter the font of the text does not have.
const FALLBACK_FAMILIES: [&str; 3] = [DEFAULT_FAMILY, "Noto Sans SC", "Noto Sans Devanagari"];

/// The data of a face, read once (system fonts are files, read again at every use otherwise).
fn face_data(id: fontdb::ID) -> Option<(Arc<dyn AsRef<[u8]> + Send + Sync>, u32)> {
    static CACHE: OnceLock<Mutex<HashMap<fontdb::ID, (Arc<dyn AsRef<[u8]> + Send + Sync>, u32)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().ok().and_then(|c| c.get(&id).cloned()) {
        return Some(hit);
    }
    let got: (Arc<dyn AsRef<[u8]> + Send + Sync>, u32) = match db().face_source(id)? {
        (fontdb::Source::Binary(b), i) => (b, i),
        _ => db().with_face_data(id, |d, i| (Arc::new(d.to_vec()) as Arc<dyn AsRef<[u8]> + Send + Sync>, i))?,
    };
    if let Ok(mut c) = cache.lock() {
        c.insert(id, got.clone());
    }
    Some(got)
}

/// The glyph of `c` in `face`. A symbol font (Wingdings, Symbol, Webdings and the like) keeps its signs at U+F000 + the code of
/// the letter: typed letters give its signs, as in other programs.
fn glyph_of(face: &ttf_parser::Face, c: char) -> Option<ttf_parser::GlyphId> {
    face.glyph_index(c).filter(|g| g.0 != 0).or_else(|| {
        let code = c as u32;
        if code >= 0x100 {
            return None;
        }
        face.tables().cmap?.subtables.into_iter().filter(|s| s.platform_id == ttf_parser::PlatformId::Windows && s.encoding_id == 0).find_map(|s| s.glyph_index(0xF000 + code).filter(|g| g.0 != 0))
    })
}

struct Collector {
    contours: Vec<Contour>,
    cur: Vec<Node>,
    last: Pt,
    ox: f64,
    oy: f64,
    s: f64,
}

impl Collector {
    fn pt(&self, x: f32, y: f32) -> Pt {
        Pt::new(self.ox + x as f64 * self.s, self.oy - y as f64 * self.s)
    }
    fn end(&mut self, closed: bool) {
        let mut nodes = std::mem::take(&mut self.cur);
        if closed && nodes.len() > 2 && nodes[0].p.dist(nodes[nodes.len() - 1].p) < 1e-9 {
            let last = nodes.pop().unwrap_or(nodes[0]);
            nodes[0].hin = last.hin;
        }
        if nodes.len() >= 2 {
            self.contours.push(Contour { nodes, closed });
        }
    }
}

impl ttf_parser::OutlineBuilder for Collector {
    fn move_to(&mut self, x: f32, y: f32) {
        self.end(false);
        self.last = self.pt(x, y);
        self.cur.push(Node::corner(self.last));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.last = self.pt(x, y);
        self.cur.push(Node::corner(self.last));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, p) = (self.pt(x1, y1), self.pt(x, y));
        let l = self.last;
        let c1 = Pt::new(l.x + 2.0 / 3.0 * (c.x - l.x), l.y + 2.0 / 3.0 * (c.y - l.y));
        let c2 = Pt::new(p.x + 2.0 / 3.0 * (c.x - p.x), p.y + 2.0 / 3.0 * (c.y - p.y));
        if let Some(n) = self.cur.last_mut() {
            n.hout = c1;
        }
        self.cur.push(Node { p, hin: c2, hout: p, smooth: false });
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (c1, c2, p) = (self.pt(x1, y1), self.pt(x2, y2), self.pt(x, y));
        if let Some(n) = self.cur.last_mut() {
            n.hout = c1;
        }
        self.cur.push(Node { p, hin: c2, hout: p, smooth: false });
        self.last = p;
    }
    fn close(&mut self) {
        self.end(true);
    }
}

/// The place between two letters where the cursor of a text stands: from its foot (a little under the baseline) to its head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caret {
    pub foot: Pt,
    pub head: Pt,
}

/// The places of the cursor in `t`, in its own coordinates: before every letter and after the last one of each line, in the order of
/// the letters (a line end is a letter too), so there is one more than letters. There is always one, in an empty text too.
pub fn carets(t: &TextData) -> Vec<Caret> {
    let size = t.size.max(0.1);
    let mut out = vec![];
    set(t, |li, ascent, pens, _| {
        let baseline = ascent + li as f64 * t.line_spacing * size;
        out.extend(pens.iter().map(|x| Caret { foot: Pt::new(*x, baseline + 0.2 * size), head: Pt::new(*x, baseline - 0.85 * size) }));
    });
    if out.is_empty() {
        out.push(Caret { foot: Pt::new(0.0, 1.2 * size), head: Pt::new(0.0, 0.15 * size) });
    }
    if let Some(bends) = t.bends() {
        out.iter_mut().for_each(|c| *c = Caret { foot: bends.apply(c.foot), head: bends.apply(c.head) });
    }
    out
}

/// The faces a letter is looked for in, by the letter.
/// With the face, what it has to be given: bold or italic made from the outlines when it has no such face of its own.
pub(crate) type Pick<'a, 'f> = &'a dyn Fn(char) -> Option<(&'a ttf_parser::Face<'f>, ttf_parser::GlyphId, Fake)>;

/// Bold and italic that `face` of `family` lacks for `t`: bold when the family has nothing heavier than its face for a text that is
/// not bold (Arial Black has one face, so it would look the same), italic when the face stands upright.
fn fake_of(t: &TextData, family: &str, face: fontdb::ID) -> Fake {
    let upright = db().face(face).is_some_and(|f| f.style == fontdb::Style::Normal);
    Fake { bold: t.bold && face_of(family, false, t.italic) == Some(face), italic: t.italic && upright }
}

/// Set the text: for every line its number, the height of the first baseline, where the pen is before each letter and after the last
/// one, and the letters of the fonts.
pub(crate) fn set(t: &TextData, mut line: impl FnMut(usize, f64, &[f64], Pick)) {
    let Some(id) = find_face(t) else { return };
    let size = t.size.max(0.1);
    let first = if face_of(&t.family, t.bold, t.italic) == Some(id) { t.family.as_str() } else { DEFAULT_FAMILY };
    let mut fakes = vec![fake_of(t, first, id)];
    // The font of the text first, then the fonts of the program for the letters it does not have (a font of one script
    // without Latin letters, a font of signs): a text never comes out empty because of its font.
    let mut ids = vec![id];
    for f in FALLBACK_FAMILIES {
        if let Some(fid) = face_of(f, t.bold, t.italic).filter(|fid| !ids.contains(fid)) {
            ids.push(fid);
            fakes.push(fake_of(t, f, fid));
        }
    }
    let data: Vec<_> = ids.iter().zip(&fakes).filter_map(|(&i, k)| face_data(i).map(|d| (d, *k))).collect();
    let faces: Vec<(ttf_parser::Face, Fake)> = data.iter().filter_map(|((d, i), k)| ttf_parser::Face::parse((**d).as_ref(), *i).ok().map(|f| (f, *k))).collect();
    let Some((main, _)) = faces.first() else { return };
    // The face and the glyph of each letter; a letter no font has takes the room of a narrow space.
    let pick = |c: char| faces.iter().find_map(|(f, k)| glyph_of(f, c).map(|g| (f, g, *k)));
    let scale = |f: &ttf_parser::Face| size / f.units_per_em().max(1) as f64;
    // A letter made bold takes as much more room as it got thicker.
    let advance_of = |c: char| pick(c).and_then(|(f, g, k)| f.glyph_hor_advance(g).map(|a| a as f64 * scale(f) + if k.bold { BOLD * size } else { 0.0 })).unwrap_or(size * 0.3);
    let lines: Vec<&str> = t.text.split('\n').collect();
    let widths: Vec<f64> = lines.iter().map(|l| l.chars().map(|c| advance_of(c) + t.spacing * size).sum::<f64>()).collect();
    let max_w = widths.iter().cloned().fold(0.0, f64::max);
    let ascent = main.ascender() as f64 * scale(main);
    for (li, letters) in lines.iter().enumerate() {
        let shift = match t.align {
            1 => (max_w - widths[li]) / 2.0,
            2 => max_w - widths[li],
            _ => 0.0,
        };
        let mut pens = vec![shift];
        let mut pen = shift;
        for c in letters.chars() {
            pen += advance_of(c) + t.spacing * size;
            pens.push(pen);
        }
        line(li, ascent, &pens, &pick);
    }
}

fn layout(t: &TextData) -> Vec<Contour> {
    let size = t.size.max(0.1);
    let lines: Vec<&str> = t.text.split('\n').collect();
    let mut out = vec![];
    set(t, |li, ascent, pens, pick| {
        let baseline = ascent + li as f64 * t.line_spacing * size;
        for (c, pen) in lines[li].chars().zip(pens) {
            if let Some((f, g, k)) = pick(c) {
                // A letter made bold grows by half of its extra room on each side, so it starts that much further right.
                let ox = *pen + if k.bold { BOLD * size / 2.0 } else { 0.0 };
                let mut col = Collector { contours: vec![], cur: vec![], last: Pt::default(), ox, oy: baseline, s: size / f.units_per_em().max(1) as f64 };
                if f.outline_glyph(g, &mut col).is_some() {
                    col.end(false);
                    if k.bold {
                        col.contours = crate::fake_style::embolden(&col.contours, BOLD * size / 2.0, size * 0.002);
                    }
                    if k.italic {
                        crate::fake_style::slant(&mut col.contours, baseline, SLANT);
                    }
                    out.extend(col.contours);
                }
            }
        }
    });
    out
}

/// The height of the line of a text that keeps its length when the text is bent: in the middle between the tops of the capitals of the
/// first line and the baseline of the last, so it does not move with the letters typed.
fn middle_line(t: &TextData) -> f64 {
    let size = t.size.max(0.1);
    let more = t.text.split('\n').count().saturating_sub(1) as f64 * t.line_spacing * size;
    ascent(t) + (more - 0.7 * size) / 2.0
}

/// The box and the middle line of the text before it is bent; `None` for a text without outlines.
pub(crate) fn straight_box(t: &TextData) -> Option<(crate::geom::Rect, f64)> {
    let straight = TextData { bend: 0.0, bend_across: 0.0, ..t.clone() };
    let b = crate::bend::box_of(&contours(&straight))?;
    Some((b, middle_line(t).clamp(b.min.y, b.max.y)))
}

/// The outlines of the text bent into its arcs.
fn bent(t: &TextData) -> Vec<Contour> {
    let straight = contours(&TextData { bend: 0.0, bend_across: 0.0, ..t.clone() });
    match t.bends() {
        Some(bends) => straight.iter().map(|c| bends.contour(c)).collect(),
        None => straight.as_ref().clone(),
    }
}

/// Distance from the top of the text box to the baseline of its first line, in millimetres.
pub fn ascent(t: &TextData) -> f64 {
    let size = t.size.max(0.1);
    let Some(id) = find_face(t) else { return size };
    db().with_face_data(id, |data, index| {
        ttf_parser::Face::parse(data, index).ok().map(|f| f.ascender() as f64 * size / f.units_per_em().max(1) as f64)
    })
    .flatten()
    .unwrap_or(size)
}

/// Glyph outlines for `t` in local coordinates (top-left origin, y down). Results are cached.
pub fn contours(t: &TextData) -> Arc<Vec<Contour>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Vec<Contour>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = serde_json::to_string(t).unwrap_or_default();
    if let Ok(c) = cache.lock() {
        if let Some(hit) = c.get(&key) {
            return hit.clone();
        }
    }
    let v = Arc::new(if t.arcs().is_straight() { layout(t) } else { bent(t) });
    if let Ok(mut c) = cache.lock() {
        if c.len() > 512 {
            c.clear();
        }
        c.insert(key, v.clone());
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box of the outlines of a text: left, top, right, bottom.
    fn bounds(t: &TextData) -> (f64, f64, f64, f64) {
        let pts: Vec<Pt> = contours(t).iter().flat_map(|c| c.nodes.iter().map(|n| n.p)).collect();
        pts.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |(a, b, c, d), p| (a.min(p.x), b.min(p.y), c.max(p.x), d.max(p.y)))
    }

    #[test]
    fn bold_and_italic_work_in_a_font_of_one_face() {
        // The mono font of the program has one face: bold and italic are made from its outlines.
        let plain = TextData { text: "l".into(), family: "Noto Sans Mono".into(), size: 10.0, ..Default::default() };
        let bold = TextData { bold: true, ..plain.clone() };
        let italic = TextData { italic: true, ..plain.clone() };
        let (p, b, i) = (bounds(&plain), bounds(&bold), bounds(&italic));
        assert!(b.2 - b.0 > p.2 - p.0 + 0.2, "bold is thicker: {p:?} {b:?}");
        let top_left = |t: &TextData| {
            let top = bounds(t).1;
            contours(t).iter().flat_map(|c| c.nodes.iter().map(|n| n.p)).filter(|p| p.y < top + 0.3).map(|p| p.x).fold(f64::MAX, f64::min)
        };
        assert!(top_left(&italic) > top_left(&plain) + 1.0, "the top leans right: {} {}", top_left(&plain), top_left(&italic));
        assert!((i.3 - p.3).abs() < 1e-6, "the foot stays on the line");
        assert!(set_width(&bold) > set_width(&plain), "a bold text takes more room");
    }

    fn set_width(t: &TextData) -> f64 {
        let mut w = 0.0;
        set(t, |_, _, pens, _| w = pens.last().copied().unwrap_or(0.0));
        w
    }

    fn outline(family: &str, text: &str) -> Vec<usize> {
        contours(&TextData { text: text.into(), family: family.into(), ..Default::default() }).iter().map(|c| c.nodes.len()).collect()
    }

    /// A font without some letters (one script only, or signs only) takes them from the fonts of the program: the text does not
    /// vanish when such a font is chosen.
    #[test]
    fn letters_a_font_does_not_have_come_from_the_fonts_of_the_program() {
        let devanagari = outline("Noto Sans Devanagari", "अ");
        assert!(!devanagari.is_empty());
        assert_eq!(outline("Noto Sans SC", "अ"), devanagari, "the Chinese font has no Devanagari: the letter comes from the Devanagari font");
        assert_eq!(outline("Noto Sans Mono", "अ"), devanagari);
        assert!(!outline("Noto Sans Devanagari", "Great intentions").is_empty());
        // Every font of the machine gives a text with Latin letters.
        for f in families() {
            assert!(!outline(&f, "Great intentions").is_empty(), "{f} gives an empty text");
        }
    }

    /// A bent text is still a text: the same letters, the ends lower (an arch) or higher (a smile) than its middle, and as wide along
    /// the arc as the straight one. A straight text is saved as before.
    #[test]
    fn a_text_is_bent_into_an_arc() {
        let t = TextData { text: "Wesołych Świąt".into(), ..Default::default() };
        let flat = contours(&t);
        let (b0, line) = straight_box(&t).unwrap();
        let w = b0.width();
        let (down, up) = (crate::bend::max_angle(w, b0.max.y - line), crate::bend::max_angle(w, line - b0.min.y));
        assert!(w > 20.0 && down == 360.0 && up == 360.0);
        for bend in [60.0, -60.0] {
            let b = contours(&TextData { bend, ..t.clone() });
            assert_eq!(b.len(), flat.len());
            let mid = |c: &Contour| c.flatten(0.02).bounds().unwrap().center();
            let (first, last) = (mid(&b[0]), mid(&b[b.len() - 1]));
            let (f0, l0) = (mid(&flat[0]), mid(&flat[flat.len() - 1]));
            assert_eq!(first.y > f0.y + 1.0, bend > 0.0);
            assert_eq!(last.y > l0.y + 1.0, bend > 0.0);
            assert!(last.x - first.x < l0.x - f0.x);
        }
        assert!(!serde_json::to_string(&t).unwrap().contains("bend"));
        assert!(contours(&TextData { text: " ".into(), bend: 90.0, ..Default::default() }).is_empty());
    }

    /// The cursor stands before every letter and after the last one, on the line of the letter, in an empty text too.
    #[test]
    fn the_cursor_has_a_place_at_every_letter() {
        let t = |text: &str| TextData { text: text.into(), ..Default::default() };
        assert_eq!(carets(&t("")).len(), 1);
        assert_eq!(carets(&t("")), [carets(&t("Ala"))[0]], "an empty text has it where the first letter will come");
        let c = carets(&t("Ala\nma"));
        assert_eq!(c.len(), 7);
        assert!(c[..4].windows(2).all(|w| w[1].foot.x > w[0].foot.x && w[1].foot.y == w[0].foot.y));
        assert!(c[4].foot.x == c[0].foot.x && c[4].foot.y > c[0].foot.y && c.iter().all(|k| k.head.y < k.foot.y));
        // The letter lies between the places round it, also in a bent text.
        for bend in [0.0, 80.0] {
            let t = TextData { bend, ..t("IIII") };
            let (c, letters) = (carets(&t), contours(&t));
            for (i, l) in letters.iter().enumerate() {
                let m = l.flatten(0.02).bounds().unwrap().center();
                let mid = |k: &Caret| Pt::new((k.foot.x + k.head.x) / 2.0, (k.foot.y + k.head.y) / 2.0);
                let (a, b) = (mid(&c[i]), mid(&c[i + 1]));
                assert!(m.x > a.x && m.x < b.x && m.dist(a) < 5.0, "{bend} {i}: {m:?} {a:?} {b:?}");
            }
        }
        let right = carets(&TextData { align: 2, ..t("Ala\nm") });
        assert!((right[3].foot.x - right[5].foot.x).abs() < 1e-9, "set to the right");
    }

    /// A font of signs (Wingdings and the like) keeps them under U+F000 + the code of the letter: a typed letter gives its sign,
    /// not a letter of another font.
    #[test]
    fn a_symbol_font_gives_its_signs_for_the_letters() {
        let Some(f) = ["Wingdings", "Webdings", "Symbol"].into_iter().find(|f| families().iter().any(|g| g == f)) else { return };
        let sign = outline(f, "A");
        assert!(!sign.is_empty(), "{f}");
        assert_ne!(sign, outline(DEFAULT_FAMILY, "A"), "{f} gives its own sign");
    }
}

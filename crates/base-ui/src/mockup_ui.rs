//! The tab of the product preview (the mockup of a plugin): the pieces of a product (the front and the back of a T-shirt, a sleeve,
//! the hood, …) drawn by the plugin in true size and colour, with the objects of the active drawing on them. An object is dragged to
//! another place or piece, resized by a corner, and turned and coloured in the column on the left, where the form of the plugin (the
//! kind, the size, …) and the colour of the product are too. Where the objects are is a section of the project
//! (`base_core::mockup`): it comes back with the file and never moves them on the work area.
//!
//! The program keeps the tab ([`MockupTab`], shown as the pane tab [`TAB`]) and the section; it calls [`show`] with the drawing and
//! stores the section it returns.
use crate::i18n::{tr, trf};
use crate::plugins_ui::{form_ui, pt};
use crate::theme;
use crate::work_panes::Content;
use base_core::geom::{Polyline, Pt, Rect, Xf};
use base_core::mockup::{self, Mockup, MockupState, Obj, Paint, Placed, Rgba};
use base_core::plugin_script::{self, Ctx};
use base_core::plugins::Registry;
use base_core::scene::{Kind, Scene};
use base_core::units::Units;
use egui::{Color32, Pos2, Rect as ERect, Sense, Stroke, Vec2};
use resvg::tiny_skia;
use std::collections::HashMap;

pub use base_core::mockup::MOCKUP_SECTION;

/// The pane tab of the product preview.
pub const TAB: Content = Content::Extra(1);
/// The item of the View menu that opens the tab.
pub const MENU: &str = "Product preview…";
/// The width of the column on the left.
const COLUMN_W: f32 = 300.0;
/// The most pixels along a side of the picture of an object.
const OBJ_PX: f64 = 1400.0;
/// The size of a corner handle, points.
const HANDLE: f32 = 9.0;

/// What the program gives the tab.
pub struct MockupHost<'a> {
    pub app: &'a str,
    /// Which drawing it is (the recovery slot of its tab): another one is a new start of the tab.
    pub slot: usize,
    pub registry: &'a Registry,
    pub scene: &'a Scene,
    /// Changes whenever the drawing does (the pictures of the objects are made again).
    pub revision: u64,
    /// Is a layer shown? Objects on hidden layers are not put on the product.
    pub layer_shown: &'a dyn Fn(usize) -> bool,
    pub units: Units,
    /// The work area, mm (for the script's `ctx`).
    pub area: (f64, f64),
}

enum Drag {
    Move { key: String, dx: f64, dy: f64 },
    Scale { key: String, scale: f64, centre: Pos2, dist: f32 },
    Pan { centre: Pt },
}

/// The picture of an object: white with the coverage as opacity, tinted with its colour when drawn.
struct ObjTex {
    tex: egui::TextureHandle,
    /// The part of the work area the picture covers.
    covers: Rect,
}

/// The state of the tab (the program keeps it while the tab is open).
pub struct MockupTab {
    state: Option<MockupState>,
    /// The section the state was read from (read again when the program's one is another: another drawing, undo, …).
    from: Option<serde_json::Value>,
    result: Option<(String, Result<Mockup, String>)>,
    pub sel: Option<String>,
    drag: Option<Drag>,
    /// Pixels (points) per mm and the point of the picture in the middle; none: the whole picture is fitted in.
    view: Option<(f64, Pt)>,
    under: Option<(String, egui::TextureHandle)>,
    over: Option<(String, egui::TextureHandle)>,
    objs: HashMap<String, ObjTex>,
    /// The objects of the drawing, and the revision of the program they were found at.
    all: Vec<Obj>,
    drawing_rev: Option<u64>,
    /// The last frame gave the program a new section (the program then counts a change, which is not one of the drawing).
    own: bool,
    /// The drawing the tab shows (see [`MockupHost::slot`]).
    slot: Option<usize>,
    /// A drag changed the placing; the program gets the section when it ends (not at every step: a change of the project makes the
    /// program do things again, as the preview).
    pending: bool,
    pub show_areas: bool,
    /// The rectangle of the picture, its zoom and its middle in the last frame.
    last: Option<(ERect, f64, Pt)>,
}

impl Default for MockupTab {
    fn default() -> Self {
        MockupTab { state: None, from: None, result: None, sel: None, drag: None, view: None, under: None, over: None, objs: HashMap::new(), all: vec![], drawing_rev: None, own: false, pending: false, slot: None, show_areas: true, last: None }
    }
}

/// The title of the tab.
pub fn title(drawing: &str) -> String {
    format!("{}: {drawing}", tr("Product preview"))
}

/// Are there product previews for this program (the menu item is shown only then)?
pub fn available(registry: &Registry, app: &str) -> bool {
    !registry.mockups(app).is_empty()
}

fn c32(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

/// A length on the product: centimetres, whole for a garment and with a tenth for something small (a mug is 8.2 cm wide), or inches
/// with a tenth.
pub fn fmt_size(u: Units, mm: f64) -> String {
    if u.is_metric() {
        // Under 30 cm the millimetres count; a whole number of centimetres is written without them.
        let tenths = (mm.abs() < 299.5 && (mm / 10.0 - (mm / 10.0).round()).abs() >= 0.05) as usize;
        format!("{:.*} cm", tenths, mm / 10.0)
    } else {
        format!("{:.1}{}", Units::Inch.from_mm(mm), Units::Inch.suffix())
    }
}

fn path_of(polys: &[Polyline], closed_only: bool) -> Option<tiny_skia::Path> {
    let mut pb = tiny_skia::PathBuilder::new();
    for p in polys {
        if p.pts.len() < 2 || (closed_only && (!p.closed || p.pts.len() < 3)) {
            continue;
        }
        pb.move_to(p.pts[0].x as f32, p.pts[0].y as f32);
        for q in &p.pts[1..] {
            pb.line_to(q.x as f32, q.y as f32);
        }
        if p.closed {
            pb.close();
        }
    }
    pb.finish()
}

fn ts(x: &Xf) -> tiny_skia::Transform {
    tiny_skia::Transform::from_row(x.a as f32, x.b as f32, x.c as f32, x.d as f32, x.e as f32, x.f as f32)
}

/// Paint the lines of a product into `pm`; `xf` takes the mm of the panel to the pixels.
fn paint_into(pm: &mut tiny_skia::Pixmap, paints: &[Paint], xf: &Xf) {
    let k = xf.det().abs().sqrt();
    for p in paints {
        if let (Some(c), Some(path)) = (p.fill, path_of(&p.polys, true)) {
            let mut paint = tiny_skia::Paint::default();
            paint.set_color_rgba8(c[0], c[1], c[2], c[3]);
            paint.anti_alias = true;
            pm.fill_path(&path, &paint, tiny_skia::FillRule::EvenOdd, ts(xf), None);
        }
        if let (Some(c), Some(path)) = (p.stroke, path_of(&p.polys, false)) {
            if p.width <= 0.0 {
                continue;
            }
            let mut paint = tiny_skia::Paint::default();
            paint.set_color_rgba8(c[0], c[1], c[2], c[3]);
            paint.anti_alias = true;
            // The width in pixels (at least a hair), so the stroke is given in the pixels, not scaled by the transform.
            let mut st = tiny_skia::Stroke { width: ((p.width * k) as f32).max(0.6), line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            if p.dash > 0.0 {
                let d = (p.dash * k) as f32;
                st.dash = tiny_skia::StrokeDash::new(vec![d, d * 0.8], 0.0);
                st.line_cap = tiny_skia::LineCap::Butt;
            }
            if let Some(path) = path.transform(ts(xf)) {
                pm.stroke_path(&path, &paint, &st, tiny_skia::Transform::identity(), None);
            }
        }
    }
}

fn to_image(pm: &tiny_skia::Pixmap) -> egui::ColorImage {
    egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data())
}

/// The picture of an object: its closed lines filled (each shape on its own, even-odd), its open ones as lines, its pictures by their
/// darkness.
fn object_picture(scene: &Scene, obj: &Obj, max_side: f64) -> Option<(egui::ColorImage, Rect)> {
    let covers = obj.bounds.inflate(1.0);
    let k = (OBJ_PX.min(max_side - 2.0) / covers.width().max(covers.height()).max(1e-3)).min(12.0);
    let (w, h) = (((covers.width() * k).ceil() as u32).max(1), ((covers.height() * k).ceil() as u32).max(1));
    let mut pm = tiny_skia::Pixmap::new(w, h)?;
    let to_px = Xf::translate(-covers.min.x, -covers.min.y).then(Xf::scale(k, k));
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    let mut shapes: Vec<(&base_core::scene::Shape, Vec<Polyline>)> = obj.ids.iter().filter_map(|id| scene.shape(*id)).map(|s| (s, s.polys())).collect();
    for part in base_core::fill_parts::parts(&shapes) {
        let s = shapes[part[0]].0;
        if let Kind::Image(im) = &s.kind {
            if im.px_w == 0 || im.px_h == 0 || im.gray.len() < (im.px_w * im.px_h) as usize {
                continue;
            }
            let Some(mut src) = tiny_skia::Pixmap::new(im.px_w, im.px_h) else { continue };
            for (px, g) in src.pixels_mut().iter_mut().zip(&im.gray) {
                let a = if im.invert { *g } else { 255 - *g };
                *px = tiny_skia::PremultipliedColorU8::from_rgba(a, a, a, a).unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
            }
            let xf = Xf::scale(im.w / im.px_w as f64, im.h / im.px_h as f64).then(s.xf).then(to_px);
            pm.draw_pixmap(0, 0, src.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, ts(&xf), None);
            continue;
        }
        let polys: Vec<Polyline> = part.iter().flat_map(|i| std::mem::take(&mut shapes[*i].1)).collect();
        if let Some(path) = path_of(&polys, true) {
            pm.fill_path(&path, &paint, tiny_skia::FillRule::EvenOdd, ts(&to_px), None);
        }
        let open: Vec<Polyline> = polys.into_iter().filter(|p| !p.closed).collect();
        if let Some(path) = path_of(&open, false).and_then(|p| p.transform(ts(&to_px))) {
            let st = tiny_skia::Stroke { width: (0.6 * k) as f32, line_cap: tiny_skia::LineCap::Round, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
            pm.stroke_path(&path, &paint, &st, tiny_skia::Transform::identity(), None);
        }
    }
    Some((to_image(&pm), covers))
}

impl MockupTab {
    /// The state for the section of the program, read again when the section is another one.
    fn sync(&mut self, section: Option<&serde_json::Value>, host: &MockupHost) {
        if self.state.is_some() && self.from.as_ref() == section {
            return;
        }
        self.from = section.cloned();
        let read = section.and_then(|v| serde_json::from_value::<MockupState>(v.clone()).ok());
        let st = read.or_else(|| {
            let (p, d) = *host.registry.mockups(host.app).first()?;
            let mut st = MockupState::new(&format!("{}/{}", p.manifest.id, d.id));
            st.values = plugin_script::defaults_of(&d.params);
            Some(st)
        });
        if st.as_ref().map(|s| &s.mockup) != self.state.as_ref().map(|s| &s.mockup) {
            self.view = None;
        }
        self.state = st;
    }

    /// Run the script when the product, its form or its colour changed.
    fn run(&mut self, host: &MockupHost) {
        let Some(st) = &self.state else { return };
        let key = format!("{}|{}|{}", st.mockup, serde_json::Value::Object(st.values.clone()), st.colour);
        if self.result.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let found = host.registry.mockups(host.app).into_iter().find(|(p, d)| format!("{}/{}", p.manifest.id, d.id) == st.mockup);
        let r = match found {
            Some((p, d)) => plugin_script::mockup(p, d, &st.values, &mockup::hex(st.product_colour()), &Ctx { app: host.app.to_string(), area_w: host.area.0, area_h: host.area.1 }),
            None => Err(trf("The plugin of this preview is not installed: {}", &[&st.mockup])),
        };
        let had = self.result.as_ref().and_then(|(_, r)| r.as_ref().ok()).map(|m| m.panels.iter().map(|p| p.id.clone()).collect::<Vec<_>>());
        if let Ok(m) = &r {
            if had.as_ref() != Some(&m.panels.iter().map(|p| p.id.clone()).collect()) {
                self.view = None;
            }
        }
        self.result = Some((key, r));
    }
}

/// The transform from the work area to the picture for a placed object (`None`: its piece is not shown).
fn placed_xf(m: &Mockup, at: &[Pt], obj: &Obj, p: &Placed, mirror: bool) -> Option<Xf> {
    let i = m.panels.iter().position(|q| q.id == p.panel)?;
    Some(mockup::object_xf(&obj.bounds, p, m.panels[i].anchor, mirror).then(Xf::translate(at[i].x, at[i].y)))
}

/// The tab: the column with the settings and the picture. Returns the new section when the person changed something.
pub fn show(ui: &mut egui::Ui, tab: &mut MockupTab, host: &MockupHost, section: Option<&serde_json::Value>) -> Option<serde_json::Value> {
    // Another drawing became the active one: its own objects, its own section (their ids and revisions say nothing across drawings).
    if tab.slot != Some(host.slot) {
        tab.slot = Some(host.slot);
        tab.state = None;
        tab.drawing_rev = None;
        tab.objs.clear();
        tab.sel = None;
        tab.drag = None;
        tab.pending = false;
        tab.own = false;
    }
    tab.sync(section, host);
    if tab.state.is_none() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| ui.label(tr("No product preview plugin is installed. Settings → Plugins… → Official plugins has one (T-shirts and hoodies).")));
        return None;
    }
    tab.run(host);
    // The objects (and their pictures) are found again when the drawing changed, not when the program only took the section of the
    // last frame: dragging an object does not draw them all again.
    if std::mem::take(&mut tab.own) && tab.drawing_rev.is_some() {
        tab.drawing_rev = Some(host.revision);
    }
    if tab.drawing_rev != Some(host.revision) {
        tab.all = mockup::objects(host.scene);
        tab.objs.clear();
        tab.drawing_rev = Some(host.revision);
    }
    let all = tab.all.clone();
    let shown: Vec<Obj> = all.iter().filter(|o| o.ids.iter().any(|id| host.scene.shape(*id).is_some_and(|s| (host.layer_shown)(s.layer)))).cloned().collect();
    if let (Some(st), Some((_, Ok(m)))) = (tab.state.as_mut(), tab.result.as_ref()) {
        st.follow(&all, m);
    }
    if tab.sel.as_ref().is_some_and(|k| !shown.iter().any(|o| o.key == *k)) {
        tab.sel = None;
    }
    let mut changed = false;
    let full = ui.available_rect_before_wrap();
    let col = ERect::from_min_size(full.min, Vec2::new(COLUMN_W.min(full.width() * 0.45), full.height()));
    let pic = ERect::from_min_max(Pos2::new(col.right() + 6.0, full.top()), full.max);
    ui.scope_builder(egui::UiBuilder::new().max_rect(col.shrink2(Vec2::new(4.0, 2.0))), |ui| {
        egui::ScrollArea::vertical().id_salt("mockup-column").auto_shrink([false, false]).show(ui, |ui| {
            changed |= column(ui, tab, host, &shown);
        });
    });
    ui.painter().vline(col.right() + 2.0, full.y_range(), Stroke::new(1.0, theme::border()));
    changed |= picture(ui, tab, host, &shown, pic);
    ui.allocate_rect(full, Sense::hover());
    if tab.drag.is_some() {
        tab.pending |= changed;
        return None;
    }
    let pending = std::mem::take(&mut tab.pending);
    if !(changed || pending) {
        return None;
    }
    let v = serde_json::to_value(tab.state.as_ref()?).ok()?;
    tab.from = Some(v.clone());
    tab.own = true;
    Some(v)
}

fn colour_button(ui: &mut egui::Ui, c: Rgba) -> Option<Rgba> {
    let mut rgb = [c[0], c[1], c[2]];
    ui.color_edit_button_srgb(&mut rgb).changed().then_some([rgb[0], rgb[1], rgb[2], 255])
}

/// The column on the left: the product, its form and colour, the chosen object.
fn column(ui: &mut egui::Ui, tab: &mut MockupTab, host: &MockupHost, shown: &[Obj]) -> bool {
    let mut changed = false;
    let reg = host.registry;
    let list: Vec<(String, String, String)> = reg.mockups(host.app).iter().map(|(p, d)| (format!("{}/{}", p.manifest.id, d.id), pt(reg, &d.name), pt(reg, &d.description))).collect();
    let Some(st) = tab.state.as_mut() else { return false };
    if list.len() > 1 {
        let cur = list.iter().find(|l| l.0 == st.mockup).map(|l| l.1.clone()).unwrap_or_else(|| st.mockup.clone());
        egui::ComboBox::from_id_salt("mockup-product").selected_text(cur).width(ui.available_width() - 8.0).show_ui(ui, |ui| {
            for (id, name, _) in &list {
                if ui.selectable_label(st.mockup == *id, name).clicked() && st.mockup != *id {
                    st.mockup = id.clone();
                    st.values = reg.mockups(host.app).iter().find(|(p, d)| format!("{}/{}", p.manifest.id, d.id) == *id).map(|(_, d)| plugin_script::defaults_of(&d.params)).unwrap_or_default();
                    changed = true;
                }
            }
        });
    } else if let Some(l) = list.first() {
        ui.label(egui::RichText::new(&l.1).strong());
    }
    if let Some(l) = list.iter().find(|l| l.0 == st.mockup) {
        if !l.2.is_empty() {
            ui.label(egui::RichText::new(&l.2).small().color(theme::text_dim()));
        }
    }
    ui.add_space(6.0);
    if let Some((_, d)) = reg.mockups(host.app).into_iter().find(|(p, d)| format!("{}/{}", p.manifest.id, d.id) == st.mockup) {
        changed |= form_ui(ui, "mockup-form", reg, &d.params, &mut st.values);
    }
    egui::Grid::new("mockup-colours").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Colour of the product"));
        if let Some(c) = colour_button(ui, st.product_colour()) {
            st.colour = mockup::hex(c);
            changed = true;
        }
        ui.end_row();
        ui.label(tr("Colour of the objects"));
        let ink = st.ink.as_deref().and_then(mockup::parse_colour).unwrap_or_else(|| mockup::ink_for(st.product_colour()));
        ui.horizontal(|ui| {
            if let Some(c) = colour_button(ui, ink) {
                st.ink = Some(mockup::hex(c));
                changed = true;
            }
            if st.ink.is_some() && ui.small_button(tr("Automatic")).on_hover_text(tr("Black on a light product, white on a dark one")).clicked() {
                st.ink = None;
                changed = true;
            }
        });
        ui.end_row();
    });
    let mut mirror = st.mirror;
    if ui.checkbox(&mut mirror, tr("Mirror image")).on_hover_text(tr("Shows the objects turned over left to right: a drawing cut mirrored reads right on the product")).changed() {
        st.set_mirror(mirror, &tab.all);
        changed = true;
    }
    ui.checkbox(&mut tab.show_areas, tr("Show the print areas"));
    let m = tab.result.as_ref().map(|(_, r)| r);
    match m {
        Some(Err(e)) => {
            ui.colored_label(theme::cancel_fill(), e);
        }
        Some(Ok(m)) => {
            for w in &m.warnings {
                ui.colored_label(theme::text_dim(), w);
            }
            let away: Vec<String> = shown.iter().filter_map(|o| st.objects.get(&o.key)).filter(|p| !m.panels.iter().any(|q| q.id == p.panel)).map(|p| p.panel.clone()).collect();
            if !away.is_empty() {
                ui.colored_label(theme::text_dim(), trf("{} objects are on pieces that are not shown", &[&away.len()]));
            }
        }
        None => {}
    }
    ui.separator();
    let sel = tab.sel.clone().and_then(|k| shown.iter().find(|o| o.key == k).cloned());
    match (sel, m.and_then(|r| r.as_ref().ok())) {
        (Some(o), Some(mk)) => {
            let Some(p) = st.objects.get(&o.key).cloned() else { return changed };
            let mut q = p.clone();
            egui::Grid::new("mockup-object").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Piece"));
                let name_of = |id: &str| mk.panels.iter().find(|x| x.id == id).map(|x| pt(reg, &x.name)).unwrap_or_else(|| id.to_string());
                egui::ComboBox::from_id_salt("mockup-piece").selected_text(name_of(&q.panel)).show_ui(ui, |ui| {
                    for pn in &mk.panels {
                        if ui.selectable_label(q.panel == pn.id, pt(reg, &pn.name)).clicked() && q.panel != pn.id {
                            q.panel = pn.id.clone();
                            q.dx = 0.0;
                            q.dy = 0.0;
                        }
                    }
                });
                ui.end_row();
                ui.label(tr("Position"));
                ui.horizontal(|ui| {
                    crate::units_ui::drag_len(ui, host.units, &mut q.dx, 1.0, None);
                    crate::units_ui::drag_len(ui, host.units, &mut q.dy, 1.0, None);
                });
                ui.end_row();
                ui.label(tr("Scale"));
                let mut pc = q.scale * 100.0;
                if ui.add(egui::DragValue::new(&mut pc).speed(0.5).range(mockup::MIN_SCALE * 100.0..=mockup::MAX_SCALE * 100.0).suffix(" %").max_decimals(1)).changed() {
                    q.scale = pc / 100.0;
                }
                ui.end_row();
                ui.label(tr("Size"));
                ui.label(format!("{} × {}", crate::units_ui::fmt_len(host.units, o.bounds.width() * q.scale, 0), crate::units_ui::fmt_len(host.units, o.bounds.height() * q.scale, 0)));
                ui.end_row();
                ui.label(tr("Rotation"));
                ui.add(egui::DragValue::new(&mut q.angle).speed(0.5).range(-180.0..=180.0).suffix("°").max_decimals(1));
                ui.end_row();
                ui.label(tr("Colour of this object"));
                ui.horizontal(|ui| {
                    if let Some(c) = colour_button(ui, st.colour_of(&o.key)) {
                        q.colour = Some(mockup::hex(c));
                    }
                    if q.colour.is_some() && ui.small_button(tr("Like the others")).clicked() {
                        q.colour = None;
                    }
                });
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Real size")).clicked() {
                    q.scale = 1.0;
                }
                if ui.button(tr("Centre")).on_hover_text(tr("In the middle of the piece, across")).clicked() {
                    q.dx = 0.0;
                }
            });
            if q != p {
                st.objects.insert(o.key.clone(), q);
                changed = true;
            }
        }
        _ => {
            ui.label(egui::RichText::new(tr("Click an object to set its place, size and colour.")).color(theme::text_dim()));
        }
    }
    ui.add_space(8.0);
    ui.label(egui::RichText::new(tr("Drag an object to move it, a corner to resize it. The wheel zooms, a drag on the background moves the picture, a double click fits it.")).small().color(theme::text_dim()));
    ui.label(egui::RichText::new(tr("Where the objects are on the product is saved with the project; it does not move them on the work area.")).small().color(theme::text_dim()));
    changed
}

/// The picture: the product, the objects on it, the print areas, the dimensions and the names of the pieces.
fn picture(ui: &mut egui::Ui, tab: &mut MockupTab, host: &MockupHost, shown: &[Obj], rect: ERect) -> bool {
    let dark = ui.visuals().dark_mode;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, if dark { Color32::from_gray(44) } else { Color32::from_gray(228) });
    let Some((_, Ok(m))) = tab.result.as_ref() else { return false };
    let m = m.clone();
    let Some(st) = tab.state.as_mut() else { return false };
    let Some(pb) = m.picture_bounds() else { return false };
    if rect.width() < 40.0 || rect.height() < 40.0 {
        return false;
    }
    let at = m.layout();
    let fit = || {
        let room = (rect.width() as f64 - 40.0).max(10.0).min((rect.height() as f64 - 60.0).max(10.0) * pb.width() / pb.height().max(1e-6));
        let z = (room / pb.width().max(1e-6)).min((rect.height() as f64 - 60.0).max(10.0) / pb.height().max(1e-6));
        (z, Pt::new(pb.center().x, pb.center().y + 8.0 / z))
    };
    let (mut zoom, mut centre) = tab.view.unwrap_or_else(fit);
    let resp = ui.interact(rect, ui.make_persistent_id("mockup-picture"), Sense::click_and_drag());
    let mid = rect.center();
    let to_screen = |p: Pt, zoom: f64, centre: Pt| Pos2::new(mid.x + ((p.x - centre.x) * zoom) as f32, mid.y + ((p.y - centre.y) * zoom) as f32);
    let to_pic = |s: Pos2, zoom: f64, centre: Pt| Pt::new(centre.x + (s.x - mid.x) as f64 / zoom, centre.y + (s.y - mid.y) as f64 / zoom);
    // The wheel zooms about the pointer.
    if resp.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y + i.zoom_delta().ln() * 200.0);
        if scroll.abs() > 0.1 {
            if let Some(hp) = resp.hover_pos() {
                let before = to_pic(hp, zoom, centre);
                zoom = (zoom * (scroll as f64 / 200.0).exp()).clamp(0.01, 50.0);
                let after = to_pic(hp, zoom, centre);
                centre = Pt::new(centre.x + before.x - after.x, centre.y + before.y - after.y);
                tab.view = Some((zoom, centre));
            }
        }
    }
    if resp.double_clicked() && tab.drag.is_none() {
        tab.view = None;
        (zoom, centre) = fit();
    }
    // The corners of an object on the screen, and which object is under a point.
    let corners = |o: &Obj, xf: &Xf, zoom: f64, centre: Pt| -> [Pos2; 4] {
        let b = o.bounds;
        [b.min, Pt::new(b.max.x, b.min.y), b.max, Pt::new(b.min.x, b.max.y)].map(|p| to_screen(xf.apply(p), zoom, centre))
    };
    let xfs: Vec<Option<Xf>> = shown.iter().map(|o| st.objects.get(&o.key).and_then(|p| placed_xf(&m, &at, o, p, st.mirror))).collect();
    let hit = |s: Pos2, zoom: f64, centre: Pt| -> Option<usize> {
        let p = to_pic(s, zoom, centre);
        (0..shown.len()).rev().find(|i| xfs[*i].and_then(|x| x.inverse()).is_some_and(|inv| shown[*i].bounds.inflate(1.0).contains(inv.apply(p))))
    };
    let mut changed = false;
    if resp.drag_started() {
        let p0 = resp.interact_pointer_pos().unwrap_or(mid);
        let sel_i = tab.sel.as_ref().and_then(|k| shown.iter().position(|o| o.key == *k));
        let on_handle = sel_i.and_then(|i| xfs[i].map(|x| (i, corners(&shown[i], &x, zoom, centre)))).filter(|(_, c)| c.iter().any(|q| q.distance(p0) <= HANDLE));
        tab.drag = if let Some((i, c)) = on_handle.filter(|_| ui.input(|inp| inp.pointer.primary_down())) {
            let centre_s = Pos2::new((c[0].x + c[2].x) / 2.0, (c[0].y + c[2].y) / 2.0);
            Some(Drag::Scale { key: shown[i].key.clone(), scale: st.objects[&shown[i].key].scale, centre: centre_s, dist: centre_s.distance(p0).max(1.0) })
        } else if let Some(i) = hit(p0, zoom, centre).filter(|_| ui.input(|inp| inp.pointer.primary_down())) {
            tab.sel = Some(shown[i].key.clone());
            let p = &st.objects[&shown[i].key];
            Some(Drag::Move { key: shown[i].key.clone(), dx: p.dx, dy: p.dy })
        } else {
            Some(Drag::Pan { centre })
        };
    }
    if resp.dragged() {
        let total = ui.input(|i| i.pointer.press_origin().zip(i.pointer.latest_pos()).map(|(a, b)| b - a)).unwrap_or_default();
        match &tab.drag {
            Some(Drag::Move { key, dx, dy }) => {
                if let Some(p) = st.objects.get_mut(key) {
                    p.dx = dx + total.x as f64 / zoom;
                    p.dy = dy + total.y as f64 / zoom;
                    changed = true;
                }
            }
            Some(Drag::Scale { key, scale, centre: c, dist }) => {
                if let (Some(p), Some(now)) = (st.objects.get_mut(key), resp.interact_pointer_pos()) {
                    p.scale = (scale * (c.distance(now) / dist) as f64).clamp(mockup::MIN_SCALE, mockup::MAX_SCALE);
                    changed = true;
                }
            }
            Some(Drag::Pan { centre: c0 }) => {
                centre = Pt::new(c0.x - total.x as f64 / zoom, c0.y - total.y as f64 / zoom);
                tab.view = Some((zoom, centre));
            }
            None => {}
        }
    }
    if resp.drag_stopped() {
        // An object dropped with its middle on another piece goes to that piece, where it was dropped.
        if let Some(Drag::Move { key, .. }) = tab.drag.take() {
            if let (Some(o), Some(p)) = (shown.iter().find(|o| o.key == key), st.objects.get(&key).cloned()) {
                if let Some(xf) = placed_xf(&m, &at, o, &p, st.mirror) {
                    let c = xf.apply(o.bounds.center());
                    if let Some(j) = m.panel_at(c).filter(|j| m.panels[*j].id != p.panel) {
                        let a = m.panels[j].anchor;
                        let q = st.objects.get_mut(&key).unwrap();
                        q.panel = m.panels[j].id.clone();
                        q.dx = c.x - at[j].x - a.x;
                        q.dy = c.y - at[j].y - a.y;
                        changed = true;
                    }
                }
            }
        }
        tab.drag = None;
    }
    if resp.clicked() {
        tab.sel = resp.interact_pointer_pos().and_then(|p| hit(p, zoom, centre)).map(|i| shown[i].key.clone());
    }
    if tab.view.is_some() {
        tab.view = Some((zoom, centre));
    }
    tab.last = Some((rect, zoom, centre));

    // The product, under and over the objects: drawn at the pixels of the screen for the part that is shown.
    // No side longer than the graphics card takes (a huge window gets a picture of fewer pixels, stretched).
    let max_side = ui.ctx().input(|i| i.max_texture_side).max(64) as f64;
    let ppp = ui.ctx().pixels_per_point() as f64;
    let ppp = ppp.min(max_side / (rect.width().max(rect.height()) as f64).max(1.0));
    let (pw, ph) = (((rect.width() as f64) * ppp).round().clamp(1.0, max_side) as u32, ((rect.height() as f64) * ppp).round().clamp(1.0, max_side) as u32);
    let run_key = tab.result.as_ref().map(|(k, _)| k.clone()).unwrap_or_default();
    let key = format!("{run_key}|{zoom:.6}|{:.4}|{:.4}|{pw}|{ph}", centre.x, centre.y);
    let pic_to_px = |o: Pt| Xf::translate(o.x - centre.x, o.y - centre.y).then(Xf::scale(zoom * ppp, zoom * ppp)).then(Xf::translate(pw as f64 / 2.0, ph as f64 / 2.0));
    for (slot, over) in [(&mut tab.under, false), (&mut tab.over, true)] {
        if slot.as_ref().is_some_and(|(k, _)| *k == key) {
            continue;
        }
        let Some(mut pm) = tiny_skia::Pixmap::new(pw, ph) else { continue };
        for (pn, o) in m.panels.iter().zip(&at) {
            paint_into(&mut pm, if over { &pn.over } else { &pn.under }, &pic_to_px(*o));
        }
        let name = if over { "mockup-over" } else { "mockup-under" };
        match slot {
            Some((k, t)) => {
                t.set(to_image(&pm), egui::TextureOptions::LINEAR);
                *k = key.clone();
            }
            None => *slot = Some((key.clone(), ui.ctx().load_texture(name, to_image(&pm), egui::TextureOptions::LINEAR))),
        }
    }
    let uv = ERect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    if let Some((_, t)) = &tab.under {
        painter.image(t.id(), rect, uv, Color32::WHITE);
    }
    // The objects.
    for (o, xf) in shown.iter().zip(&xfs) {
        let Some(xf) = xf else { continue };
        if !tab.objs.contains_key(&o.key) {
            let Some((img, covers)) = object_picture(host.scene, o, max_side) else { continue };
            let tex = ui.ctx().load_texture(format!("mockup-obj-{}", o.key), img, egui::TextureOptions::LINEAR);
            tab.objs.insert(o.key.clone(), ObjTex { tex, covers });
        }
        let ot = &tab.objs[&o.key];
        let c = ot.covers;
        let pts = [c.min, Pt::new(c.max.x, c.min.y), c.max, Pt::new(c.min.x, c.max.y)].map(|p| to_screen(xf.apply(p), zoom, centre));
        let uvs = [Pos2::new(0.0, 0.0), Pos2::new(1.0, 0.0), Pos2::new(1.0, 1.0), Pos2::new(0.0, 1.0)];
        let mut mesh = egui::Mesh::with_texture(ot.tex.id());
        let col = c32(st.colour_of(&o.key));
        for (p, u) in pts.iter().zip(uvs) {
            mesh.vertices.push(egui::epaint::Vertex { pos: *p, uv: u, color: col });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(egui::Shape::mesh(mesh));
    }
    if let Some((_, t)) = &tab.over {
        painter.image(t.id(), rect, uv, Color32::WHITE);
    }
    let ink = if dark { Color32::from_gray(225) } else { Color32::from_gray(40) };
    // The print areas, the names of the pieces, the dimensions.
    let dragging = matches!(tab.drag, Some(Drag::Move { .. }));
    for (pn, o) in m.panels.iter().zip(&at) {
        if tab.show_areas || dragging {
            let pts: Vec<Pos2> = pn.area.pts.iter().map(|p| to_screen(Pt::new(p.x + o.x, p.y + o.y), zoom, centre)).collect();
            let c = if mockup::lightness(st.product_colour()) > 0.5 { Color32::from_rgba_unmultiplied(0, 90, 200, 150) } else { Color32::from_rgba_unmultiplied(130, 200, 255, 160) };
            for i in 0..pts.len() {
                painter.extend(egui::Shape::dashed_line(&[pts[i], pts[(i + 1) % pts.len()]], Stroke::new(1.0, c), 5.0, 4.0));
            }
        }
        let b = pn.bounds();
        let base = to_screen(Pt::new(b.center().x + o.x, b.max.y + o.y), zoom, centre);
        painter.text(base + Vec2::new(0.0, 8.0), egui::Align2::CENTER_TOP, pt(host.registry, &pn.name), egui::FontId::proportional(14.0), ink);
        for d in &pn.dims {
            let (n, len) = mockup::dim_side(d);
            let off = |p: Pt, k: f64| to_screen(Pt::new(p.x + o.x + n.x * d.offset * k, p.y + o.y + n.y * d.offset * k), zoom, centre);
            let (a, bb) = (off(d.a, 1.0), off(d.b, 1.0));
            let st_ = Stroke::new(1.0, ink);
            painter.line_segment([a, bb], st_);
            painter.line_segment([off(d.a, 0.0), off(d.a, 1.15)], Stroke::new(0.6, ink));
            painter.line_segment([off(d.b, 0.0), off(d.b, 1.15)], Stroke::new(0.6, ink));
            for (p, q) in [(a, bb), (bb, a)] {
                let dir = (q - p).normalized();
                let side = Vec2::new(-dir.y, dir.x);
                painter.add(egui::Shape::convex_polygon(vec![p, p + dir * 7.0 + side * 3.0, p + dir * 7.0 - side * 3.0], ink, Stroke::NONE));
            }
            let mut ang = (bb - a).angle();
            if !(-std::f32::consts::FRAC_PI_2..=std::f32::consts::FRAC_PI_2).contains(&ang) {
                ang += std::f32::consts::PI;
            }
            let galley = painter.layout_no_wrap(fmt_size(host.units, len), egui::FontId::proportional(12.0), ink);
            let gs = galley.size();
            let mid_p = Pos2::new((a.x + bb.x) / 2.0, (a.y + bb.y) / 2.0);
            let up = Vec2::angled(ang - std::f32::consts::FRAC_PI_2);
            let along = Vec2::angled(ang);
            let pos = mid_p - along * (gs.x / 2.0) + up * (gs.y + 2.0);
            painter.add(egui::epaint::TextShape::new(pos, galley, ink).with_angle(ang));
        }
    }
    // The chosen object: its box with corners; red when it sticks out of its piece.
    if let Some(i) = tab.sel.as_ref().and_then(|k| shown.iter().position(|o| o.key == *k)) {
        if let (Some(xf), Some(p)) = (xfs[i], st.objects.get(&shown[i].key)) {
            let c = corners(&shown[i], &xf, zoom, centre);
            let pan = m.panels.iter().position(|q| q.id == p.panel);
            let out = pan.is_some_and(|j| {
                let b = shown[i].bounds;
                [b.min, Pt::new(b.max.x, b.min.y), b.max, Pt::new(b.min.x, b.max.y)].iter().any(|q| {
                    let w = xf.apply(*q);
                    !m.panels[j].area.contains(Pt::new(w.x - at[j].x, w.y - at[j].y))
                })
            });
            let col = if out { Color32::from_rgb(220, 40, 40) } else { theme::accent() };
            painter.add(egui::Shape::closed_line(c.to_vec(), Stroke::new(1.5, col)));
            for q in c {
                painter.rect(ERect::from_center_size(q, Vec2::splat(HANDLE)), 1.0, Color32::WHITE, Stroke::new(1.2, col), egui::StrokeKind::Middle);
            }
            if out {
                let top = c.iter().map(|q| q.y).fold(f32::MAX, f32::min);
                let x = c.iter().map(|q| q.x).sum::<f32>() / 4.0;
                painter.text(Pos2::new(x, top - 6.0), egui::Align2::CENTER_BOTTOM, tr("Sticks out of the piece"), egui::FontId::proportional(12.0), col);
            }
        }
    }
    let hover_handle = resp.hover_pos().is_some_and(|hp| {
        tab.sel.as_ref().and_then(|k| shown.iter().position(|o| o.key == *k)).and_then(|i| xfs[i].map(|x| corners(&shown[i], &x, zoom, centre))).is_some_and(|c| c.iter().any(|q| q.distance(hp) <= HANDLE))
    });
    if hover_handle || matches!(tab.drag, Some(Drag::Scale { .. })) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
    } else if matches!(tab.drag, Some(Drag::Move { .. })) || resp.hover_pos().is_some_and(|hp| hit(hp, zoom, centre).is_some()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    // The zoom buttons of every picture, over its lower left corner (×1.0 is the whole product).
    let whole = fit().0;
    let hint = tr("Drag an object to move it, a corner to resize it. The wheel zooms, a drag on the background moves the picture, a double click fits it.");
    let cmd = crate::zoom_bar::overlay(ui, rect, (zoom / whole.max(1e-9)) as f32, &hint);
    match cmd {
        Some(crate::zoom_bar::ZoomCmd::In) => tab.view = Some(((zoom * crate::zoom_bar::STEP as f64).clamp(0.01, 50.0), centre)),
        Some(crate::zoom_bar::ZoomCmd::Out) => tab.view = Some(((zoom / crate::zoom_bar::STEP as f64).clamp(0.01, 50.0), centre)),
        Some(crate::zoom_bar::ZoomCmd::Whole) => tab.view = None,
        Some(crate::zoom_bar::ZoomCmd::FitObjects) | None => {}
    }
    if cmd.is_some() {
        ui.ctx().request_repaint();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    impl MockupTab {
        /// Where a point of the picture was on the screen in the last frame.
        fn screen_of(&self, p: Pt) -> Pos2 {
            let (r, z, c) = self.last.unwrap();
            Pos2::new(r.center().x + ((p.x - c.x) * z) as f32, r.center().y + ((p.y - c.y) * z) as f32)
        }
    }

    #[test]
    fn an_object_dragged_onto_another_piece_goes_there_and_the_section_follows() {
        let dir = std::env::temp_dir().join(format!("bc-mockup-ui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("t")).unwrap();
        std::fs::write(dir.join("t/plugin.json"), r#"{"id":"t","name":"T","mockups":[{"id":"m","name":"Two squares","script":"m.rhai"}]}"#).unwrap();
        std::fs::write(dir.join("t/m.rhai"), r#"
            fn mockup(p, ctx) {
                let sq = [[0.0, 0.0], [300.0, 0.0], [300.0, 300.0], [0.0, 300.0]];
                let a = polygon(sq);
                a.fill = ctx.colour;
                #{ panels: [#{ id: "front", name: "Front", under: a, area: sq, anchor: [150.0, 150.0] }, #{ id: "back", name: "Back", under: a, area: sq }] }
            }"#).unwrap();
        let reg = Registry::load(&dir);
        let mut scene = Scene::default();
        let id = scene.add(0, Kind::Rect { w: 40.0, h: 40.0 }, Xf::translate(10.0, 10.0));
        let shown = |_: usize| true;
        let host = MockupHost { app: "lightcreator", slot: 0, registry: &reg, scene: &scene, revision: 1, layer_shown: &shown, units: Units::Mm, area: (300.0, 200.0) };
        let mut tab = MockupTab::default();
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let screen = ERect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 600.0));
        let mut section: Option<serde_json::Value> = None;
        let saved = std::cell::Cell::new(0);
        let mut time = 0.0;
        let mut frame = |tab: &mut MockupTab, section: &mut Option<serde_json::Value>, events: Vec<egui::Event>| {
            time += 0.1;
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, time: Some(time), ..Default::default() }, |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    if let Some(v) = show(ui, tab, &host, section.as_ref()) {
                        *section = Some(v);
                        saved.set(saved.get() + 1);
                    }
                });
            });
            out.textures_delta.clear();
        };
        frame(&mut tab, &mut section, vec![]);
        frame(&mut tab, &mut section, vec![]);
        assert!(section.is_none(), "opening the tab changes nothing in the project");
        let button = |at: Pos2, down: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        // The object is on the front, its middle at the anchor; the back is the next panel in the row.
        let at = tab.screen_of(Pt::new(150.0, 150.0));
        let to = tab.screen_of(Pt::new(300.0 + mockup::GAP + 150.0 + 20.0, 150.0 + 10.0));
        frame(&mut tab, &mut section, vec![egui::Event::PointerMoved(at), button(at, true)]);
        frame(&mut tab, &mut section, vec![egui::Event::PointerMoved(at + Vec2::new(12.0, 0.0))]);
        frame(&mut tab, &mut section, vec![egui::Event::PointerMoved(to)]);
        assert_eq!(saved.get(), 0, "nothing is given to the program while the object is being dragged");
        frame(&mut tab, &mut section, vec![button(to, false)]);
        frame(&mut tab, &mut section, vec![]);
        assert_eq!(saved.get(), 1, "the place is given once, when the drag ends");
        let st: MockupState = serde_json::from_value(section.clone().unwrap()).unwrap();
        let p = &st.objects[&format!("s{id}")];
        assert_eq!(p.panel, "back");
        assert!((p.dx - 20.0).abs() < 1.0 && (p.dy - 10.0).abs() < 1.0, "{p:?}");
        assert_eq!(tab.sel, Some(format!("s{id}")), "the dragged object is the chosen one");
        std::fs::remove_dir_all(dir).ok();
    }

    /// The zoom bar of every picture: zoom in and out about the middle, and back to the whole product; the scale says ×1.0 for it.
    #[test]
    fn the_picture_has_the_zoom_buttons() {
        let dir = std::env::temp_dir().join(format!("bc-mockup-zoom-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("t")).unwrap();
        std::fs::write(dir.join("t/plugin.json"), r#"{"id":"t","name":"T","mockups":[{"id":"m","name":"Square","script":"m.rhai"}]}"#).unwrap();
        std::fs::write(dir.join("t/m.rhai"), "fn mockup(p, ctx) { let a = polygon([[0, 0], [300, 0], [300, 300], [0, 300]]); #{ panels: [#{ id: \"front\", under: a, area: [[0, 0], [300, 0], [300, 300], [0, 300]] }] } }").unwrap();
        let reg = Registry::load(&dir);
        let scene = Scene::default();
        let shown = |_: usize| true;
        let host = MockupHost { app: "lightcreator", slot: 0, registry: &reg, scene: &scene, revision: 1, layer_shown: &shown, units: Units::Mm, area: (300.0, 200.0) };
        let mut tab = MockupTab::default();
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let screen = ERect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 600.0));
        let mut time = 0.0;
        let mut frame = |tab: &mut MockupTab, events: Vec<egui::Event>| {
            time += 0.1;
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, time: Some(time), ..Default::default() }, |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| assert!(show(ui, tab, &host, None).is_none(), "zooming changes nothing in the project"));
            });
            out.textures_delta.clear();
        };
        frame(&mut tab, vec![]);
        frame(&mut tab, vec![]);
        let (pic, whole, centre) = tab.last.unwrap();
        let mut buttons: Vec<ERect> = ctx.viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().filter(|w| w.sense.senses_click() && (w.rect.width() - w.rect.height()).abs() < 1.0 && w.rect.width() < 40.0 && pic.contains_rect(w.rect) && w.rect.bottom() > pic.bottom() - 40.0 && w.rect.left() < pic.left() + 120.0).map(|w| w.rect)).collect());
        buttons.sort_by(|a, b| a.left().total_cmp(&b.left()));
        assert_eq!(buttons.len(), 3, "zoom in, zoom out, the whole picture: {buttons:?}");
        let mut click = |tab: &mut MockupTab, b: ERect| {
            let at = b.center();
            let press = |down| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
            frame(tab, vec![egui::Event::PointerMoved(at), press(true)]);
            frame(tab, vec![press(false)]);
            frame(tab, vec![]);
        };
        click(&mut tab, buttons[0]);
        let (z, c) = tab.view.unwrap();
        assert!((z / whole - crate::zoom_bar::STEP as f64).abs() < 1e-6, "zoomed in once: {}", z / whole);
        assert!((c.x - centre.x).abs() < 1e-6 && (c.y - centre.y).abs() < 1e-6, "about the middle");
        click(&mut tab, buttons[1]);
        click(&mut tab, buttons[1]);
        assert!((tab.view.unwrap().0 * crate::zoom_bar::STEP as f64 / whole - 1.0).abs() < 1e-6, "zoomed out twice");
        click(&mut tab, buttons[2]);
        assert!(tab.view.is_none(), "the whole product again");
        assert!(tab.sel.is_none() && tab.drag.is_none(), "the buttons do not pick or drag anything");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn another_drawing_with_the_same_revision_shows_its_own_objects() {
        let dir = std::env::temp_dir().join(format!("bc-mockup-two-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("t")).unwrap();
        std::fs::write(dir.join("t/plugin.json"), r#"{"id":"t","name":"T","mockups":[{"id":"m","name":"Square","script":"m.rhai"}]}"#).unwrap();
        std::fs::write(dir.join("t/m.rhai"), "fn mockup(p, ctx) { let a = polygon([[0, 0], [300, 0], [300, 300], [0, 300]]); #{ panels: [#{ id: \"front\", under: a, area: [[0, 0], [300, 0], [300, 300], [0, 300]] }] } }").unwrap();
        let reg = Registry::load(&dir);
        let mut one = Scene::default();
        one.add(0, Kind::Rect { w: 40.0, h: 40.0 }, Xf::IDENTITY);
        let mut two = Scene::default();
        two.add(0, Kind::Ellipse { w: 10.0, h: 10.0 }, Xf::IDENTITY);
        two.add(0, Kind::Ellipse { w: 10.0, h: 10.0 }, Xf::translate(20.0, 0.0));
        let shown = |_: usize| true;
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut tab = MockupTab::default();
        for (slot, scene, n) in [(0, &one, 1), (1, &two, 2), (0, &one, 1)] {
            let host = MockupHost { app: "lightcreator", slot, registry: &reg, scene, revision: 7, layer_shown: &shown, units: Units::Mm, area: (300.0, 200.0) };
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| show(ui, &mut tab, &host, None));
            });
            out.textures_delta.clear();
            assert_eq!(tab.all.len(), n, "the objects of drawing {slot}");
            assert_eq!(tab.state.as_ref().unwrap().objects.len(), n);
        }
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn sizes_on_a_product_are_centimetres_or_inches() {
        assert_eq!(fmt_size(Units::Mm, 523.0), "52 cm");
        assert_eq!(fmt_size(Units::Cm, 700.0), "70 cm");
        // A mug: 82 mm is not 8 cm.
        assert_eq!(fmt_size(Units::Mm, 82.0), "8.2 cm");
        assert_eq!(fmt_size(Units::Mm, 210.0), "21 cm");
        assert_eq!(fmt_size(Units::Mm, 299.8), "30 cm");
        assert!(fmt_size(Units::Inch, 254.0).starts_with("10.0"));
    }

    #[test]
    fn an_object_is_drawn_filled_with_its_hole() {
        let mut scene = Scene::default();
        let c = base_core::bezier::Contour::rect(20.0, 20.0);
        let mut hole = base_core::bezier::Contour::rect(10.0, 10.0);
        hole = hole.transformed(&Xf::translate(5.0, 5.0));
        scene.add(0, Kind::Bezier(vec![c, hole]), Xf::translate(50.0, 50.0));
        let o = &mockup::objects(&scene)[0];
        let (img, covers) = object_picture(&scene, o, 2048.0).unwrap();
        let [w, h] = img.resolution();
        assert!(w > 100 && h > 100);
        let at = |x: f64, y: f64| img.pixels()[(((y - covers.min.y) / covers.height() * h as f64) as usize) * w + ((x - covers.min.x) / covers.width() * w as f64) as usize].a();
        // The ring is filled, the hole in its middle and the space round it are not.
        assert!(at(52.5, 60.0) > 200, "ring");
        assert!(at(60.0, 60.0) < 30, "hole");
        assert!(at(covers.min.x + 0.2, covers.min.y + 0.2) < 30, "outside");
        // The hole as an object of its own in a group (a traced picture) is a hole all the same.
        let Kind::Bezier(cs) = scene.shapes[0].kind.clone() else { unreachable!() };
        let mut two = Scene::default();
        let units: Vec<_> = cs.into_iter().map(|c| base_core::groups::Unit { group: None, ids: vec![two.add(0, Kind::Bezier(vec![c]), Xf::translate(50.0, 50.0))] }).collect();
        two.group_units(&units).unwrap();
        let (same, _) = object_picture(&two, &mockup::objects(&two)[0], 2048.0).unwrap();
        assert_eq!(same.pixels().len(), img.pixels().len());
        assert!(same == img);
    }
}

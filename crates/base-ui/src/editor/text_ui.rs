//! The text tool of every program: a click puts a text on the page, and the Properties tab edits it.
use crate::units_ui::UnitAfter;
use super::{EditorHost, EditorShapeOps};
use crate::i18n::tr;
use crate::units_ui::drag_len;
use crate::widgets::section_title;
use base_core::geom::{Pt, Xf};
use base_core::scene::Kind;
use base_core::text::TextData;
use egui::RichText;

/// Put a text without letters on the active layer, with its top-left corner at `at`, select it and type in it there. It takes the
/// settings of the text changed last.
pub fn place<H: EditorHost>(h: &mut H, at: Pt) {
    h.checkpoint();
    let layer = h.ed().active_layer;
    let text = TextData { text: String::new(), ..h.ed().text_default.clone() };
    let id = h.scene_mut().add(layer, Kind::Text(text), Xf::translate(at.x, at.y));
    super::text_edit::start(h, id, true);
    h.touch();
    h.show_properties_tab();
}

/// How many fonts the open list shows at once.
const FONTS_SEEN: usize = 10;

/// The sample of each font in the open list, written in that font.
const SAMPLE: &str = "ABCabc";

/// The sample of `family` as a picture `h` points high (white, tinted when drawn), made from the outlines of its letters;
/// `None` when the font gives nothing.
fn sample_image(family: &str, h: f32, ppp: f32) -> Option<egui::ColorImage> {
    let t = TextData { text: SAMPLE.into(), family: family.into(), size: 1.0, ..Default::default() };
    let contours = base_core::text::contours(&t);
    let (mut x1, mut y0, mut y1) = (0.0f64, f64::MAX, f64::MIN);
    for n in contours.iter().flat_map(|c| c.nodes.iter()) {
        x1 = x1.max(n.p.x);
        y0 = y0.min(n.p.y);
        y1 = y1.max(n.p.y);
    }
    if contours.is_empty() || y1 <= y0 {
        return None;
    }
    // The letters fill the height, the line is cut at six times the height (a very wide font).
    let k = (h * ppp) as f64 / (y1 - y0).max(1e-6);
    let (pw, ph) = (((x1 * k).ceil() as u32 + 2).min((h * ppp * 6.0) as u32), (h * ppp).ceil() as u32 + 2);
    let mut pb = resvg::tiny_skia::PathBuilder::new();
    let at = |p: base_core::geom::Pt| ((p.x * k) as f32 + 1.0, ((p.y - y0) * k) as f32 + 1.0);
    for c in contours.iter() {
        let Some(first) = c.nodes.first() else { continue };
        let (x, y) = at(first.p);
        pb.move_to(x, y);
        let segs = c.nodes.windows(2).map(|w| (w[0], w[1])).chain(c.closed.then(|| (c.nodes[c.nodes.len() - 1], *first)));
        for (a, b) in segs {
            let ((ax, ay), (bx, by), (x, y)) = (at(a.hout), at(b.hin), at(b.p));
            pb.cubic_to(ax, ay, bx, by, x, y);
        }
        pb.close();
    }
    let path = pb.finish()?;
    let mut pm = resvg::tiny_skia::Pixmap::new(pw, ph)?;
    let mut paint = resvg::tiny_skia::Paint::default();
    paint.set_color(resvg::tiny_skia::Color::WHITE);
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, resvg::tiny_skia::FillRule::Winding, resvg::tiny_skia::Transform::identity(), None);
    Some(egui::ColorImage::from_rgba_premultiplied([pw as usize, ph as usize], pm.data()))
}

/// The samples made so far, by font; a few new ones each frame so that the list opens at once.
#[derive(Clone, Default)]
struct Samples(std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Option<egui::TextureHandle>>>>);

/// How many samples of fonts were made, and how many of them are pictures.
#[cfg(test)]
pub(super) fn samples_made(ctx: &egui::Context) -> (usize, usize) {
    let s: Samples = ctx.data_mut(|d| d.get_temp_mut_or_default::<Samples>(egui::Id::unique("font_samples")).clone());
    let m = s.0.lock().unwrap();
    (m.len(), m.values().filter(|t| t.is_some()).count())
}

/// One row of the open list: the name of the font, and its sample beside it once it is made.
fn font_row(ui: &mut egui::Ui, fam: &str, selected: bool, samples: &Samples, budget: &mut usize) -> egui::Response {
    let h = ui.spacing().interact_size.y;
    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return r;
    }
    let vis = ui.style().interact_selectable(&r, selected);
    if selected || r.hovered() || r.highlighted() || r.has_focus() {
        ui.painter().rect_filled(rect, vis.corner_radius, vis.weak_bg_fill);
    }
    let tex = {
        let mut map = samples.0.lock().unwrap_or_else(|e| e.into_inner());
        if !map.contains_key(fam) && *budget > 0 {
            *budget -= 1;
            let img = sample_image(fam, h * 0.7, ui.ctx().pixels_per_point());
            map.insert(fam.to_string(), img.map(|i| ui.ctx().load_texture(format!("font-sample-{fam}"), i, egui::TextureOptions::LINEAR)));
        } else if !map.contains_key(fam) {
            ui.ctx().request_repaint();
        }
        map.get(fam).cloned().flatten()
    };
    // The sample at the right end of the row, the name before it (cut when it is long).
    let ppp = ui.ctx().pixels_per_point();
    let size = tex.as_ref().map_or(egui::vec2(h * 3.6, h), |t| egui::vec2(t.resolution()[0] as f32 / ppp, t.resolution()[1] as f32 / ppp));
    let img = egui::Rect::from_min_size(egui::pos2(rect.right() - 4.0 - size.x, rect.center().y - size.y / 2.0), size);
    let name_rect = egui::Rect::from_min_max(rect.min, egui::pos2(img.left() - 8.0, rect.bottom()));
    let galley = ui.painter().layout_no_wrap(fam.to_string(), egui::TextStyle::Button.resolve(ui.style()), vis.text_color());
    ui.painter().with_clip_rect(name_rect.intersect(ui.clip_rect())).galley(egui::pos2(rect.left() + 4.0, rect.center().y - galley.size().y / 2.0), galley, vis.text_color());
    if let Some(tex) = tex {
        ui.painter().image(tex.id(), img, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), vis.text_color());
    }
    r
}

/// The font `by` places down (negative: up) the list from `current`, kept inside the list; the first one when `current` is
/// not in it (it was filtered out). `None` when there is nothing to move.
fn step_family(list: &[String], current: &str, by: i32) -> Option<String> {
    if by == 0 || list.is_empty() {
        return None;
    }
    let next = match list.iter().position(|f| f == current) {
        Some(i) => (i as i32 + by).clamp(0, list.len() as i32 - 1) as usize,
        None => 0,
    };
    (list[next] != current).then(|| list[next].clone())
}

/// The section of the Properties tab for one selected text. Draws nothing for anything else.
pub fn section<H: EditorHost>(h: &mut H, ui: &mut egui::Ui) {
    let [id] = h.ed().sel[..] else { return };
    let Some(Kind::Text(orig)) = h.scene().shape(id).map(|s| s.kind.clone()) else { return };
    let units = h.units();
    let mut t: TextData = orig.clone();
    ui.separator();
    section_title(ui, "type", &tr("Text"));
    let r = ui.add(egui::TextEdit::multiline(&mut t.text).desired_rows(3).desired_width(f32::INFINITY));
    let mut undo_point = r.gained_focus();
    egui::Grid::new("text_props").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
        ui.label(tr("Font"));
        // Ten fonts are seen at once; the search field and the margins come on top.
        let row = ui.spacing().interact_size.y + ui.spacing().item_spacing.y;
        let list_h = row * FONTS_SEEN as f32;
        egui::ComboBox::from_id_salt("font_family").width(190.0).height(list_h + 3.0 * row).selected_text(t.family.clone()).show_ui(ui, |ui| {
            // Wider than the button: the name of each font and its sample beside it.
            ui.set_min_width(340.0);
            let samples: Samples = ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Samples>(egui::Id::unique("font_samples")).clone());
            let mut budget = 6;
            // The arrows go through the open list and change the font at once (taken before the search field sees them).
            let (down, up) = ui.input_mut(|i| (i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown), i.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)));
            ui.add(egui::TextEdit::singleline(&mut h.ed_mut().font_filter).hint_text(tr("Search")));
            let q = h.ed().font_filter.to_lowercase();
            let shown: Vec<String> = base_core::text::families().into_iter().filter(|f| q.is_empty() || f.to_lowercase().contains(&q)).collect();
            let stepped = step_family(&shown, &t.family, down as i32 - up as i32);
            if let Some(f) = &stepped {
                t.family = f.clone();
                undo_point = true;
            }
            egui::ScrollArea::vertical().max_height(list_h).auto_shrink([false, true]).show(ui, |ui| {
                for fam in shown {
                    let r = font_row(ui, &fam, t.family == fam, &samples, &mut budget);
                    if stepped.as_ref() == Some(&fam) {
                        r.scroll_to_me(None);
                    }
                    if r.clicked() {
                        t.family = fam;
                        undo_point = true;
                    }
                }
            });
        });
        ui.end_row();
        ui.label(tr("Size"));
        drag_len(ui, units, &mut t.size, 0.2, Some((0.5, 1000.0)));
        ui.end_row();
        ui.label(tr("Style"));
        ui.horizontal(|ui| {
            ui.checkbox(&mut t.bold, tr("Bold"));
            ui.checkbox(&mut t.italic, tr("Italic"));
        });
        ui.end_row();
        ui.label(tr("Letter spacing"));
        ui.add(egui::DragValue::new(&mut t.spacing).speed(0.005).range(-0.5..=3.0));
        ui.end_row();
        ui.label(tr("Line spacing"));
        ui.add(egui::DragValue::new(&mut t.line_spacing).speed(0.01).range(0.5..=5.0));
        ui.end_row();
        ui.label(tr("Arc"));
        ui.horizontal(|ui| {
            for (side, sign, name, hint) in super::bend_ui::WAYS {
                ui.label(sign).on_hover_text(tr(name));
                let angle = if side { &mut t.bend_across } else { &mut t.bend };
                ui.add(egui::DragValue::new(angle).speed(1.0).range(-360.0..=360.0).max_decimals(1).unit("°")).on_hover_text(format!("{}\n{}", tr(name), tr(hint)));
            }
        });
        ui.end_row();
        ui.label(tr("Align"));
        ui.horizontal(|ui| {
            for (i, n) in [tr("Left"), tr("Centre"), tr("Right")].into_iter().enumerate() {
                ui.selectable_value(&mut t.align, i as u8, RichText::new(n));
            }
        });
        ui.end_row();
    });
    if ui.button(tr("Convert to curves")).on_hover_text(tr("Turn the text into editable Bézier shapes")).clicked() {
        h.to_curves();
        h.touch();
        return;
    }
    if t != orig {
        change(h, id, t, undo_point, ui.input(|i| i.time));
    }
}

/// Make the text `id` into `t`. One step of undo for each burst of typing: at the first change after the field got
/// the keyboard (`undo_point`) or after a pause. A text that was just put there has its step already.
pub(crate) fn change<H: EditorHost + ?Sized>(h: &mut H, id: u64, t: TextData, undo_point: bool, now: f64) {
    let fresh = h.ed().text_edit.as_ref().is_some_and(|e| e.id == id && e.fresh);
    if !fresh && (undo_point || now - h.ed().text_changed_at > 0.8) {
        h.checkpoint();
    }
    if let Some(e) = h.ed_mut().text_edit.as_mut().filter(|e| e.id == id && !t.text.trim().is_empty()) {
        e.fresh = false;
    }
    h.ed_mut().text_changed_at = now;
    h.ed_mut().text_default = TextData { text: String::new(), bend: 0.0, ..t.clone() };
    if let Some(s) = h.scene_mut().unlocked_mut(id) {
        s.kind = Kind::Text(t);
    }
    h.touch();
}

#[cfg(test)]
mod tests {
    use super::{sample_image, step_family};

    /// The sample of a font is a picture of ABCabc in it, as high as asked, wider than high, and not the same in another font.
    #[test]
    fn the_sample_of_a_font_is_its_letters() {
        let a = sample_image("Noto Sans", 14.0, 2.0).expect("a sample");
        assert!((28..=32).contains(&a.resolution()[1]) && a.resolution()[0] > a.resolution()[1] * 2, "{:?}", a.resolution());
        let ink = |i: &egui::ColorImage| i.pixels().iter().filter(|p| p.a() > 128).count();
        assert!(ink(&a) > 100, "the letters are drawn");
        let b = sample_image("Noto Sans Mono", 14.0, 2.0).expect("a sample");
        assert!(a.resolution() != b.resolution() || ink(&a) != ink(&b), "another font, another sample");
    }

    #[test]
    fn the_arrows_step_through_the_fonts_and_stop_at_the_ends() {
        let l: Vec<String> = ["Arial", "Courier", "Times"].iter().map(|s| s.to_string()).collect();
        assert_eq!(step_family(&l, "Arial", 1).as_deref(), Some("Courier"));
        assert_eq!(step_family(&l, "Courier", -1).as_deref(), Some("Arial"));
        assert_eq!(step_family(&l, "Times", 1), None, "the last stays");
        assert_eq!(step_family(&l, "Arial", -3), None, "the first stays");
        assert_eq!(step_family(&l, "Arial", 5).as_deref(), Some("Times"));
        assert_eq!(step_family(&l, "Hidden by the search", 1).as_deref(), Some("Arial"));
        assert_eq!(step_family(&l, "Arial", 0), None);
        assert_eq!(step_family(&[], "Arial", 1), None);
    }
}

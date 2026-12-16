//! Nesting areas: a rectangle of the drawing made into a place to nest shapes in (`Shape::nest_area`). It is drawn dashed with a pale
//! fill and never made (no job, preview, export or plot has it); *Nest into the area* on the right bar puts as many of the selected
//! shapes into it as fit, by their real outlines, around what already lies there.
use super::EditorHost;
use crate::i18n::{tr, trf};
use base_core::geom::{Polyline, Pt, Xf};
use base_core::scene::{Kind, Shape};

/// The colour of a nesting area on the work area.
pub const AREA_INK: egui::Color32 = egui::Color32::from_rgb(0x2a, 0x9d, 0x8f);

/// The corners of a rectangle shape in the drawing, in order round it.
pub fn corners(s: &Shape) -> Option<[Pt; 4]> {
    let Kind::Rect { w, h } = s.kind else { return None };
    Some([Pt::new(0.0, 0.0), Pt::new(w, 0.0), Pt::new(w, h), Pt::new(0.0, h)].map(|c| s.xf.apply(c)))
}

/// The selected shapes that can be switched between a rectangle and a nesting area: all of them unlocked rectangles (or areas, which
/// can always be switched back). `None` when the selection has anything else.
fn switchable<H: EditorHost>(h: &H) -> Option<Vec<u64>> {
    let sel = &h.ed().sel;
    let ok = !sel.is_empty() && sel.iter().all(|id| h.scene().shape(*id).is_some_and(|s| !s.locked && (s.nest_area || matches!(s.kind, Kind::Rect { .. }))));
    ok.then(|| sel.clone())
}

/// Can the selection be made into nesting areas (or back into rectangles)?
pub fn can_switch<H: EditorHost>(h: &H) -> bool {
    switchable(h).is_some()
}

/// Are all the selected shapes nesting areas (the entry then turns them back into rectangles)?
pub fn all_areas<H: EditorHost>(h: &H) -> bool {
    let sel = &h.ed().sel;
    !sel.is_empty() && sel.iter().all(|id| h.scene().shape(*id).is_some_and(|s| s.nest_area))
}

/// The label of the switch for the selection.
pub fn switch_label<H: EditorHost>(h: &H) -> &'static str {
    if all_areas(h) {
        "Back to a rectangle"
    } else {
        "Make nesting area"
    }
}

/// The selected rectangles become nesting areas, or, when all of them are areas already, rectangles again.
pub fn switch<H: EditorHost>(h: &mut H) {
    let Some(ids) = switchable(h) else { return };
    let to = !all_areas(h);
    h.checkpoint();
    for id in &ids {
        if let Some(s) = h.scene_mut().shape_mut(*id) {
            s.nest_area = to;
        }
    }
    h.touch();
    h.say(if to { tr("The rectangle is a nesting area now: it is never burned, milled or plotted. Select shapes and use Nest into the area.").to_string() } else { tr("The nesting area is a rectangle again.").to_string() });
}

/// Is there something to nest: an area in the drawing and an unlocked shape selected that is not one?
pub fn can_nest<H: EditorHost>(h: &H) -> bool {
    h.scene().shapes.iter().any(|s| s.nest_area) && h.ed().sel.iter().any(|id| h.scene().shape(*id).is_some_and(|s| !s.locked && !s.nest_area))
}

/// The nesting areas of the drawing in the order of their numbers: the order they were made in.
pub fn areas(scene: &base_core::scene::Scene) -> Vec<u64> {
    let mut ids: Vec<u64> = scene.shapes.iter().filter(|s| s.nest_area).map(|s| s.id).collect();
    ids.sort_unstable();
    ids
}

/// The number of a nesting area, from 1, as it is written on it and in the window that asks which area to fill.
pub fn number(scene: &base_core::scene::Scene, id: u64) -> Option<usize> {
    areas(scene).iter().position(|a| *a == id).map(|i| i + 1)
}

/// The area to fill: the selected one, or the only one of the drawing; `None` when there are several to choose from. `Err` with what
/// to tell the person.
fn the_area<H: EditorHost>(h: &H) -> Result<Option<u64>, &'static str> {
    let chosen: Vec<u64> = h.ed().sel.iter().copied().filter(|id| h.scene().shape(*id).is_some_and(|s| s.nest_area)).collect();
    match chosen.len() {
        1 => return Ok(Some(chosen[0])),
        0 => {}
        _ => return Err("Select only one nesting area."),
    }
    let all = areas(h.scene());
    match all.len() {
        0 => Err("Make a rectangle a nesting area first: right click on it."),
        1 => Ok(Some(all[0])),
        _ => Ok(None),
    }
}

/// Nest the selected shapes into the nesting area: the selected one, the only one, or, when there are several, the one chosen in the
/// window that opens (`window`).
pub fn nest_into_area<H: EditorHost>(h: &mut H) {
    match the_area(h) {
        Ok(Some(id)) => nest_into(h, id),
        Ok(None) => {
            if h.ed().sel.iter().any(|id| h.scene().shape(*id).is_some_and(|s| !s.locked && !s.nest_area)) {
                h.ed_mut().nest_pick = true;
            } else {
                h.say(tr("Select something first.").to_string());
            }
        }
        Err(msg) => h.say(tr(msg).to_string()),
    }
}

/// The window that asks which nesting area the selected shapes go into: a button for each area, by its number; the area under the
/// mouse is drawn stronger on the work area.
pub fn window<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    h.ed_mut().nest_hover = None;
    if !h.ed().nest_pick {
        return;
    }
    let all = areas(h.scene());
    if all.len() < 2 {
        h.ed_mut().nest_pick = false;
        return;
    }
    let mut open = true;
    let (mut chosen, mut hover, mut cancel) = (None, None, false);
    crate::window::popup(ctx, "w_nest_pick", &tr("Which nesting area?"), [320.0, 120.0], &mut open, |ui| {
        ui.label(tr("There are several nesting areas: choose the one to fill with the selected shapes."));
        ui.add_space(4.0);
        // The buttons in the colour of the areas (not the red of the theme when the mouse is over one or it has the focus).
        let v = &mut ui.visuals_mut().widgets;
        v.inactive.bg_stroke = egui::Stroke::new(1.0, AREA_INK.gamma_multiply(0.35));
        for w in [&mut v.hovered, &mut v.active] {
            w.bg_stroke = egui::Stroke::new(1.5, AREA_INK);
            w.weak_bg_fill = AREA_INK.gamma_multiply(0.18);
            w.bg_fill = AREA_INK.gamma_multiply(0.18);
        }
        ui.visuals_mut().selection.stroke = egui::Stroke::new(1.5, AREA_INK);
        for (i, id) in all.iter().enumerate() {
            let b = ui.add_sized([ui.available_width(), 26.0], egui::Button::new(egui::RichText::new(trf("Nesting area {}", &[&(i + 1)])).color(AREA_INK).strong()));
            if b.hovered() {
                hover = Some(*id);
            }
            if b.clicked() {
                chosen = Some(*id);
            }
        }
        ui.add_space(4.0);
        ui.reset_style();
        cancel = ui.button(tr("Cancel")).clicked();
    });
    h.ed_mut().nest_hover = hover;
    if let Some(id) = chosen {
        h.ed_mut().nest_pick = false;
        h.ed_mut().nest_hover = None;
        nest_into(h, id);
    } else if cancel || !open {
        h.ed_mut().nest_pick = false;
    }
}

/// Nest the selected shapes into the nesting area `area_id`: as many as fit, by their real outlines (open lines by the band round
/// them), at the gap and in the turns of *Nest shapes…*, around the shapes that already lie in the area. A group is one part. What
/// does not fit stays where it was and stays selected.
pub fn nest_into<H: EditorHost + ?Sized>(h: &mut H, area_id: u64) {
    let Some(corners) = h.scene().shape(area_id).and_then(corners) else {
        // Only a rectangle is filled (the editor keeps areas rectangles; an area of another shape can only be switched back).
        h.say(tr("Make a rectangle a nesting area first: right click on it.").to_string());
        return;
    };
    // The parts: the selected unlocked shapes, those of one group together.
    let mut parts: Vec<(Option<u64>, Vec<u64>)> = vec![];
    for id in h.ed().sel.clone() {
        let Some(s) = h.scene().shape(id).filter(|s| !s.locked && !s.nest_area) else { continue };
        match s.group.and_then(|g| parts.iter().position(|(k, _)| *k == Some(g))) {
            Some(i) => parts[i].1.push(id),
            None => parts.push((s.group, vec![id])),
        }
    }
    if parts.is_empty() {
        h.say(tr("Select something first.").to_string());
        return;
    }
    let moving: Vec<u64> = parts.iter().flat_map(|(_, ids)| ids.iter().copied()).collect();
    let outline = |ids: &[u64], h: &H| -> Vec<Polyline> { ids.iter().filter_map(|id| h.scene().shape(*id)).flat_map(|s| s.polys()).filter(|p| p.pts.len() >= 2).collect() };
    let outlines: Vec<Vec<Polyline>> = parts.iter().map(|(_, ids)| outline(ids, h)).collect();
    // What already lies in the area (also on hidden layers, locked or not) is kept clear of.
    let bounds = base_core::design::box_of(&[Polyline::new(corners.to_vec(), true)]);
    let walls: Vec<Vec<Polyline>> = h
        .scene()
        .shapes
        .iter()
        .filter(|s| !s.nest_area && !moving.contains(&s.id))
        .filter(|s| s.bounds().zip(bounds).is_some_and(|(b, a)| b.max.x > a.min.x && b.min.x < a.max.x && b.max.y > a.min.y && b.min.y < a.max.y))
        .map(|s| s.polys().into_iter().filter(|p| p.pts.len() >= 2).collect())
        .collect();
    let st = &h.ed().design;
    let (gap, turns) = (st.gap.max(0.0), st.turns.max(1));
    let places = match base_core::nest::nest_in_area(&outlines, &walls, corners, gap, turns) {
        Ok(p) => p,
        Err(_) => {
            h.say(tr("The nesting area must be a rectangle with square corners.").to_string());
            return;
        }
    };
    let placed = places.iter().filter(|p| p.is_some()).count();
    if placed == 0 {
        h.say(tr("Nothing fits in the nesting area.").to_string());
        return;
    }
    h.checkpoint();
    let mut left: Vec<u64> = vec![];
    for ((_, ids), xf) in parts.iter().zip(&places) {
        match xf {
            Some(xf) => move_all(h, ids, xf),
            None => left.extend(ids.iter().copied()),
        }
    }
    h.touch();
    if left.is_empty() {
        h.say(trf("{} shapes nested in the area", &[&placed]));
    } else {
        let n = parts.len() - placed;
        h.ed_mut().sel = left;
        h.say(trf("{} shapes nested in the area, {} did not fit and stay selected", &[&placed, &n]));
    }
}

fn move_all<H: EditorHost + ?Sized>(h: &mut H, ids: &[u64], xf: &Xf) {
    for id in ids {
        if let Some(s) = h.scene_mut().shape_mut(*id) {
            s.xf = s.xf.then(*xf);
        }
    }
}

/// Paint the nesting areas: a pale fill and the name in the first corner (the dashed outline is drawn with the other shapes).
pub fn paint<H: EditorHost>(h: &H, painter: &egui::Painter, o: egui::Pos2) {
    let numbers = areas(h.scene());
    for s in h.scene().shapes.iter().filter(|s| s.nest_area && h.layer_visible(s.layer)) {
        let Some(c) = corners(s) else { continue };
        let pts: Vec<egui::Pos2> = c.iter().map(|p| h.w2s(o, *p)).collect();
        // The area whose button in the window of choice is under the mouse stands out.
        let lit = h.ed().nest_hover == Some(s.id);
        let stroke = if lit { egui::Stroke::new(2.5, AREA_INK) } else { egui::Stroke::NONE };
        painter.add(egui::Shape::convex_polygon(pts.clone(), AREA_INK.gamma_multiply(if lit { 0.25 } else { 0.08 }), stroke));
        let at = pts.iter().copied().fold(pts[0], |a, p| if p.y < a.y - 0.5 || ((p.y - a.y).abs() <= 0.5 && p.x < a.x) { p } else { a });
        let n = numbers.iter().position(|a| *a == s.id).map_or(0, |i| i + 1);
        painter.text(at + egui::vec2(4.0, 3.0), egui::Align2::LEFT_TOP, trf("Nesting area {}", &[&n]), egui::FontId::proportional(if lit { 13.0 } else { 11.0 }), AREA_INK);
    }
}

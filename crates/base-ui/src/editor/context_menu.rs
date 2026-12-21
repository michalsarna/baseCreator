//! The menu of the right mouse button on the work area, the same in every program: the standard commands of the Edit and
//! Arrange menus, greyed out when they do not apply to the selection, and for a selected text the ways to cut it into pieces. A
//! program that wants other entries draws its own `canvas_context_menu`.
use super::EditorHost;
use crate::i18n::tr;
use crate::menu::StdAct;
use crate::{icons, theme};
use base_core::scene::Kind;

/// What the selection allows.
struct Sel {
    any: bool,
    unlocked: bool,
    locked: bool,
    grouped: bool,
    several: bool,
    image: bool,
    /// Shapes, none of them a picture (they can be turned into one).
    to_image: bool,
}

fn selection<H: EditorHost>(h: &H) -> Sel {
    let shapes: Vec<_> = h.ed().sel.iter().filter_map(|id| h.scene().shape(*id)).collect();
    Sel {
        any: !shapes.is_empty(),
        unlocked: shapes.iter().any(|s| !s.locked),
        locked: shapes.iter().any(|s| s.locked),
        grouped: shapes.iter().any(|s| s.group.is_some()),
        several: shapes.len() >= 2,
        image: shapes.len() == 1 && matches!(shapes[0].kind, Kind::Image(_)),
        to_image: !shapes.is_empty() && !shapes.iter().any(|s| matches!(s.kind, Kind::Image(_))),
    }
}

/// Is the command available for this selection?
fn allowed<H: EditorHost>(h: &H, s: &Sel, act: StdAct) -> bool {
    match act {
        StdAct::Copy | StdAct::Duplicate => s.any,
        StdAct::Paste => !h.ed().clipboard.is_empty(),
        StdAct::Delete | StdAct::FlipH | StdAct::FlipV | StdAct::RotCw | StdAct::RotCcw | StdAct::ToFront | StdAct::ToBack | StdAct::Align(_) | StdAct::CenterOnBed | StdAct::EditNodes | StdAct::ToPath => s.unlocked,
        StdAct::Group | StdAct::CenterEachOther => s.several,
        StdAct::Ungroup => s.grouped,
        StdAct::Lock | StdAct::RoundCorners | StdAct::ToCurves => s.unlocked,
        StdAct::BoolUnion | StdAct::BoolIntersect | StdAct::BoolSubtract | StdAct::BoolXor => s.several,
        StdAct::OffsetShape => s.any,
        StdAct::AutoJoin | StdAct::ClosePath | StdAct::DogboneCorners | StdAct::GridArray | StdAct::CircleArray | StdAct::CopyAlongPath | StdAct::NestShapes => s.any,
        StdAct::Unlock => s.locked,
        StdAct::AdjustImage | StdAct::EditImage | StdAct::TraceImage | StdAct::StyleTrace => s.image,
        StdAct::ToImage => s.to_image,
        StdAct::BendArc | StdAct::ToggleNestArea | StdAct::NestIntoArea => act.enabled(h),
        _ => act.enabled(h),
    }
}

/// The entries, with the English label (translated where it is drawn), in the order they are shown. `None` is a line.
fn entries() -> Vec<Option<(StdAct, &'static str)>> {
    use StdAct::*;
    vec![
        Some((Copy, "Copy")),
        Some((Paste, "Paste")),
        Some((Duplicate, "Duplicate")),
        Some((Delete, "Delete")),
        Some((SelectAll, "Select all")),
        None,
        Some((Group, "Group")),
        Some((Ungroup, "Ungroup")),
        Some((Lock, "Lock")),
        Some((Unlock, "Unlock")),
        None,
        Some((FlipH, "Flip horizontal")),
        Some((FlipV, "Flip vertical")),
        Some((RotCw, "Rotate 90° CW")),
        Some((RotCcw, "Rotate 90° CCW")),
        Some((BendArc, "Bend into an arc…")),
    ]
}

/// The submenu "Arrange": order, alignment, centring, nodes.
fn arrange_entries() -> Vec<Option<(StdAct, &'static str)>> {
    use StdAct::*;
    vec![
        Some((ToFront, "Bring to front")),
        Some((ToBack, "Send to back")),
        None,
        Some((Align(0), "Align left")),
        Some((Align(1), "Align centre (H)")),
        Some((Align(2), "Align right")),
        Some((Align(3), "Align top")),
        Some((Align(4), "Align centre (V)")),
        Some((Align(5), "Align bottom")),
        None,
        Some((CenterOnBed, "Centre on bed")),
        Some((CenterEachOther, "Centre on each other")),
        Some((NestIntoArea, "Nest into the area")),
        None,
        Some((EditNodes, "Edit nodes")),
        Some((ToPath, "Convert to path")),
    ]
}

/// The submenu "Shape operations".
fn shape_op_entries() -> Vec<Option<(StdAct, &'static str)>> {
    use StdAct::*;
    vec![
        Some((BoolUnion, "Union")),
        Some((BoolIntersect, "Intersection")),
        Some((BoolSubtract, "Subtract")),
        Some((BoolXor, "Exclusive or")),
        None,
        Some((OffsetShape, "Offset shape…")),
        Some((RoundCorners, "Round corners…")),
        Some((ToCurves, "Convert to curves")),
        None,
        Some((AutoJoin, "Auto-join paths…")),
        Some((ClosePath, "Close path with tolerance…")),
        Some((DogboneCorners, "Dogbone / T-bone corners…")),
    ]
}

/// The submenu "Arrays and nesting".
fn array_entries() -> Vec<Option<(StdAct, &'static str)>> {
    use StdAct::*;
    vec![
        Some((GridArray, "Grid array…")),
        Some((CircleArray, "Circular array…")),
        Some((CopyAlongPath, "Copy along path…")),
        None,
        Some((NestShapes, "Nest shapes…")),
        Some((NestIntoArea, "Nest into the area")),
    ]
}

/// Draw the menu on a right click and run the command that was chosen.
pub fn context_menu<H: EditorHost>(h: &mut H, ui: &mut egui::Ui, resp: &egui::Response) {
    let mut chosen: Option<StdAct> = None;
    let mut to_zone = false;
    let mut cut: Option<base_core::text_split::Split> = None;
    resp.context_menu(|ui| {
        let sel = selection(h);
        let mut item = |ui: &mut egui::Ui, act: StdAct, label: &'static str| {
            let on = allowed(h, &sel, act);
            let ink = if on { theme::text() } else { theme::text().gamma_multiply(0.4) };
            let btn = egui::Button::image_and_text(icons::slot(Some(act.icon()), ink), tr(label));
            if ui.add_enabled(on, btn).clicked() {
                chosen = Some(act);
                ui.close();
            }
        };
        for e in entries() {
            match e {
                Some((act, label)) => item(ui, act, label),
                None => {
                    ui.separator();
                }
            }
        }
        // A text of several lines, words or letters: each of them a text of its own.
        for (how, label, icon) in super::split_text::WAYS {
            if super::split_text::can_split(h, how) && ui.add(egui::Button::image_and_text(icons::slot(Some(icon), theme::text()), tr(label))).clicked() {
                cut = Some(how);
                ui.close();
            }
        }
        ui.separator();
        ui.menu_button((icons::slot(Some("shapes"), theme::text()), tr("Arrange")), |ui| {
            for e in arrange_entries() {
                match e {
                    Some((act, label)) => item(ui, act, label),
                    None => {
                        ui.separator();
                    }
                }
            }
        });
        ui.menu_button((icons::slot(Some("squares-unite"), theme::text()), tr("Shape operations")), |ui| {
            for e in shape_op_entries() {
                match e {
                    Some((act, label)) => item(ui, act, label),
                    None => {
                        ui.separator();
                    }
                }
            }
        });
        ui.menu_button((icons::slot(Some("grid-3x3"), theme::text()), tr("Arrays and nesting")), |ui| {
            for e in array_entries() {
                match e {
                    Some((act, label)) => item(ui, act, label),
                    None => {
                        ui.separator();
                    }
                }
            }
        });
        if sel.image {
            ui.separator();
            item(ui, StdAct::AdjustImage, "Adjust image…");
            item(ui, StdAct::EditImage, "Edit image…");
            item(ui, StdAct::TraceImage, "Trace image…");
            item(ui, StdAct::StyleTrace, "Style trace…");
        }
        if sel.to_image {
            ui.separator();
            item(ui, StdAct::ToImage, "Convert to image…");
        }
        // A rectangle (or several) becomes a nesting area, an area a rectangle again.
        if super::nest_area::can_switch(h) {
            ui.separator();
            let btn = egui::Button::image_and_text(icons::slot(Some(StdAct::ToggleNestArea.icon()), theme::text()), tr(super::nest_area::switch_label(h)));
            if ui.add(btn).on_hover_text(tr("A nesting area is a place to nest shapes in: it is drawn dashed and never burned, milled or plotted. Nest into the area on the right bar fills it with the selected shapes.")).clicked() {
                chosen = Some(StdAct::ToggleNestArea);
                ui.close();
            }
        }
        if h.can_add_zones() {
            ui.separator();
            let btn = egui::Button::image_and_text(icons::slot(Some(ZONE_ICON), theme::text()), tr("Add as no-go zone"));
            if ui.add_enabled(sel.unlocked, btn).on_hover_text(tr("The machine will never enter the place of the selected shapes: each one becomes a no-go zone of the device (a circle when it is round, otherwise the rectangle round it) and is removed from the drawing.")).clicked() {
                to_zone = true;
                ui.close();
            }
        }
    });
    let _ = ui;
    if let Some(act) = chosen {
        act.run(h);
    }
    if to_zone {
        add_as_zones(h);
    }
    if let Some(how) = cut {
        super::split_text::split_texts(h, how);
    }
}

/// The icon of the entry "Add as no-go zone".
const ZONE_ICON: &str = "ban";

/// Every unlocked selected shape becomes a no-go zone of the device and leaves the drawing (undo brings the shapes back; the zones
/// stay with the device until they are deleted on their panel).
pub fn add_as_zones<H: EditorHost>(h: &mut H) {
    let ids: Vec<u64> = h.ed().sel.iter().copied().filter(|id| h.scene().shape(*id).is_some_and(|s| !s.locked)).collect();
    let made: Vec<base_core::zones::ZoneShape> = ids.iter().filter_map(|id| h.scene().shape(*id)).filter_map(|s| base_core::zones::shape_around(&s.polys())).collect();
    if made.is_empty() {
        return;
    }
    let n = made.len();
    let zones = made.into_iter().enumerate().map(|(i, shape)| base_core::zones::Zone { name: if n == 1 { tr("No-go zone").to_string() } else { format!("{} {}", tr("No-go zone"), i + 1) }, enabled: true, shape, z_range: None }).collect();
    h.add_zones(zones);
    h.ed_mut().sel = ids;
    super::EditorCommands::delete_selection(h);
    h.say(crate::i18n::trf("{} no-go zones added to the device", &[&n.to_string()]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_has_an_icon_that_exists_and_no_command_is_listed_twice() {
        let have: std::collections::HashSet<&str> = icons::all_names().into_iter().collect();
        assert!(have.contains("shapes"), "icon of the Arrange submenu");
        let mut seen: Vec<StdAct> = vec![];
        for (act, label) in entries().into_iter().chain(arrange_entries()).chain(shape_op_entries()).chain(array_entries()).flatten() {
            assert!(have.contains(act.icon()), "icon of {act:?}");
            // Nesting into the area is in Arrange too, where it is looked for (the wish of a user).
            assert!(!seen.contains(&act) || act == StdAct::NestIntoArea, "{act:?} twice");
            assert!(!label.is_empty());
            seen.push(act);
        }
        for (_, label, icon) in super::super::split_text::WAYS {
            assert!(have.contains(icon) && !label.is_empty(), "{icon}");
        }
        // The six alignments are all there.
        assert_eq!(seen.iter().filter(|a| matches!(a, StdAct::Align(_))).count(), 6);
    }
}

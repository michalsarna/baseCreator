//! The panel of the groups: a tab of the side panel that is there while a shape of a group is selected. It shows the groups of the
//! selection as a tree, with the groups inside them and their shapes. A click on a line selects that group or that shape alone on
//! the work area, where it can be moved, turned and changed although it lies in a group; a double click (or the pencil) names a group.
use super::{EditorHost, Tool};
use crate::i18n::{tr, trf};
use crate::{icons, theme};
use base_core::groups::{Item, Row};
use base_core::scene::{Kind, Shape};
use egui::{Align2, FontId, RichText, Sense};
use std::collections::HashSet;

/// The id of the tab.
pub const TAB_ID: &str = "groups";

/// The English title of the tab.
pub const TAB: &str = "Groups";

/// The translated title of the tab.
pub fn tab_label() -> &'static str {
    tr("Groups")
}

/// What the panel remembers.
#[derive(Clone, Debug, Default)]
pub struct GroupTree {
    /// The groups that are folded up.
    closed: HashSet<u64>,
    /// The group being named, what is typed, and whether the field has had the keyboard.
    naming: Option<(u64, String, bool)>,
    /// The groups that were selected in the last frame: when others are, the tab comes forward.
    seen: Vec<u64>,
    /// The tab that was shown before this one came forward by itself: it comes back when no group is selected any more.
    before: Option<&'static str>,
}

/// Is a shape of a group selected (the tab is shown then)?
pub fn group_selected<H: EditorHost + ?Sized>(h: &H) -> bool {
    !h.ed().locked && h.ed().sel.iter().any(|id| h.scene().shape(*id).is_some_and(|s| s.group.is_some()))
}

/// Called in every frame before the tabs are drawn, with the id of the tab that is shown. Returns the tab the side panel goes to
/// by itself: this one when a group becomes selected, another is selected or one is made; the one that was shown before, when no
/// group is selected any more. A tab chosen while the same group stays selected is left alone.
pub fn follow<H: EditorHost + ?Sized>(h: &mut H, shown: &'static str) -> Option<&'static str> {
    let mut now: Vec<u64> = if h.ed().locked { vec![] } else { h.ed().sel.iter().filter_map(|id| h.scene().shape(*id).and_then(|s| s.group)).collect() };
    now.sort_unstable();
    now.dedup();
    let st = &mut h.ed_mut().groups;
    let other = now != st.seen;
    let gone = now.is_empty();
    st.seen = now;
    if shown == TAB_ID {
        return gone.then(|| st.before.take().unwrap_or("properties"));
    }
    if other && !gone {
        st.before = Some(shown);
        return Some(TAB_ID);
    }
    None
}

const ROW_H: f32 = 24.0;
const INDENT: f32 = 14.0;

/// What a shape is called in the tree: its kind, with the words of a text and the name of a picture.
fn shape_name(s: &Shape) -> String {
    match &s.kind {
        _ if s.nest_area => tr("Nesting area").to_string(),
        Kind::Rect { .. } => tr("Rectangle").to_string(),
        Kind::Ellipse { .. } => tr("Ellipse").to_string(),
        Kind::Path(_) | Kind::Bezier(_) => tr("Path").to_string(),
        Kind::Image(im) if im.name.trim().is_empty() => tr("Picture").to_string(),
        Kind::Image(im) => format!("{}: {}", tr("Picture"), short(&im.name)),
        Kind::Text(t) => format!("{}: {}", tr("Text"), short(&t.text)),
    }
}

/// The first line of a text, not too long for a line of the tree.
fn short(t: &str) -> String {
    let line = t.trim().lines().next().unwrap_or_default();
    if line.chars().count() > 24 {
        line.chars().take(23).chain(['…']).collect()
    } else {
        line.to_string()
    }
}

fn shape_icon(s: &Shape) -> &'static str {
    match &s.kind {
        Kind::Rect { .. } => "square",
        Kind::Ellipse { .. } => "circle",
        Kind::Path(_) | Kind::Bezier(_) => "spline",
        Kind::Image(_) => "image",
        Kind::Text(_) => "type",
    }
}

/// The name a group is shown by: its own, or its number.
fn group_name(id: u64, name: &str) -> String {
    if name.is_empty() { trf("Group {}", &[&id]) } else { name.to_string() }
}

/// Select the shapes of a line alone, or with `multi` add them to the selection (or take them out when they are all in it).
fn pick<H: EditorHost + ?Sized>(h: &mut H, item: &Item, multi: bool) {
    let ids = match item {
        Item::Group { id, .. } => h.scene().group_members(*id),
        Item::Shape(id) => vec![*id],
    };
    let ed = h.ed_mut();
    ed.node_sel.clear();
    ed.active_seg = None;
    ed.rotate_mode = false;
    if !multi {
        ed.sel = ids;
        ed.ghost_sel.clear();
    } else if ids.iter().all(|id| ed.sel.contains(id)) {
        ed.sel.retain(|id| !ids.contains(id));
    } else {
        let have: HashSet<u64> = ed.sel.iter().copied().collect();
        ed.sel.extend(ids.into_iter().filter(|id| !have.contains(id)));
    }
    // The handles that move and size the selection belong to the select tool; a shape can also be taken straight into the nodes.
    if !matches!(ed.tool, Tool::Select | Tool::Node) {
        super::select_tool(ed, Tool::Select);
    }
}

/// The panel.
pub fn panel<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui) {
    ui.label(RichText::new(tr("Groups")).strong());
    ui.label(RichText::new(tr("Click a group or an object to select it on the work area; Ctrl or Shift adds to the selection. Double-click a group to name it.")).color(theme::text_dim()));
    ui.add_space(4.0);
    let rows = h.scene().group_rows(&h.ed().sel, &h.ed().groups.closed);
    // The lines that are selected as they stand: the whole groups and the single shapes.
    let units = super::commands::selection_units(h);
    let groups: HashSet<u64> = units.iter().filter_map(|u| u.group).collect();
    let shapes: HashSet<u64> = units.iter().filter(|u| u.group.is_none()).flat_map(|u| u.ids.iter().copied()).collect();
    if h.ed().groups.naming.as_ref().is_some_and(|(g, ..)| !rows.iter().any(|r| matches!(&r.item, Item::Group { id, .. } if id == g))) {
        h.ed_mut().groups.naming = None;
    }
    let deepest = rows.iter().map(|r| r.depth).max().unwrap_or(0) as f32;
    let wide = ui.available_width().max(deepest * INDENT + 200.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::both().id_salt("groups_tree").auto_shrink([false, false]).show_rows(ui, ROW_H, rows.len(), |ui, seen| {
        for row in &rows[seen] {
            let on = match &row.item {
                Item::Group { id, .. } => groups.contains(id),
                Item::Shape(id) => shapes.contains(id),
            };
            line(h, ui, row, on, wide);
        }
    });
}

/// One line of the tree.
fn line<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui, row: &Row, on: bool, wide: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(wide, ROW_H), Sense::hover());
    let key = match &row.item {
        Item::Group { id, .. } => ("group", *id),
        Item::Shape(id) => ("shape", *id),
    };
    let resp = ui.interact(rect, ui.scope_id().with(key), Sense::click());
    if on {
        ui.painter().rect_filled(rect, 4.0, theme::accent().gamma_multiply(0.25));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, theme::panel_dark());
    }
    let left = rect.left() + 2.0 + row.depth as f32 * INDENT;
    let square = |x: f32, side: f32| egui::Rect::from_center_size(egui::pos2(x + side / 2.0, rect.center().y), egui::vec2(side, side));
    // A thin line down for every group the line lies in.
    for d in 0..row.depth {
        let x = rect.left() + 10.0 + d as f32 * INDENT;
        ui.painter().line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], egui::Stroke::new(1.0, theme::text_dim().gamma_multiply(0.35)));
    }
    let font = FontId::proportional(14.0);
    let multi = ui.input(|i| i.modifiers.shift || i.modifiers.command);
    match &row.item {
        Item::Group { id, name, open } => {
            let fold = square(left, 16.0);
            let fold_resp = ui.interact(fold.expand(3.0), ui.scope_id().with(("fold", *id)), Sense::click());
            icons::paint(ui, fold, if *open { "chevron-down" } else { "chevron-right" }, theme::text());
            icons::paint(ui, square(left + 20.0, 15.0), "group", theme::accent());
            let from = egui::pos2(left + 40.0, rect.center().y);
            if h.ed().groups.naming.as_ref().is_some_and(|(g, ..)| g == id) {
                name_field(h, ui, *id, egui::Rect::from_min_max(egui::pos2(from.x - 2.0, rect.top() + 1.0), egui::pos2(rect.right().min(from.x + 190.0), rect.bottom() - 1.0)));
                return;
            }
            let name_shown = group_name(*id, name);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, true, on, &name_shown));
            let text = ui.painter().text(from, Align2::LEFT_CENTER, &name_shown, font, theme::text());
            let pencil = square(text.right() + 8.0, 13.0);
            let pencil_resp = ui.interact(pencil.expand(4.0), ui.scope_id().with(("name", *id)), Sense::click()).on_hover_text(tr("Name the group"));
            if resp.hovered() || pencil_resp.hovered() {
                icons::paint(ui, pencil, "pencil", if pencil_resp.hovered() { theme::accent() } else { theme::text_dim() });
            }
            if fold_resp.clicked() {
                let closed = &mut h.ed_mut().groups.closed;
                if !closed.remove(id) {
                    closed.insert(*id);
                }
            } else if pencil_resp.clicked() || resp.double_clicked() || resp.triple_clicked() {
                // A quick click on another line just before makes the double click a triple one.
                h.ed_mut().groups.naming = Some((*id, name.clone(), false));
            } else if resp.clicked() {
                pick(h, &row.item, multi);
            }
        }
        Item::Shape(id) => {
            let Some((name, icon, layer, locked)) = h.scene().shape(*id).map(|s| (shape_name(s), shape_icon(s), s.layer, s.locked)) else { return };
            let shown = h.layer_visible(layer);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::TreeItem, true, on, &name));
            // The colour of the layer in a ring: a dark one is seen on a dark panel too.
            ui.painter().circle(square(left, 16.0).center(), 4.5, h.layer_color(layer), egui::Stroke::new(1.0, theme::text_dim()));
            icons::paint(ui, square(left + 20.0, 15.0), icon, if shown { theme::text() } else { theme::text_dim() });
            let text = ui.painter().text(egui::pos2(left + 40.0, rect.center().y), Align2::LEFT_CENTER, name, font, if shown { theme::text() } else { theme::text_dim() });
            if locked {
                icons::paint(ui, square(text.right() + 8.0, 13.0), "lock", theme::text_dim());
            }
            if resp.clicked() {
                pick(h, &row.item, multi);
            }
        }
    }
}

/// The field with the name of a group: Enter or a click elsewhere keeps it, Escape does not.
fn name_field<H: EditorHost + ?Sized>(h: &mut H, ui: &mut egui::Ui, id: u64, rect: egui::Rect) {
    let Some((_, mut text, focused)) = h.ed_mut().groups.naming.take() else { return };
    let resp = ui.put(rect, egui::TextEdit::singleline(&mut text).hint_text(trf("Group {}", &[&id])).char_limit(60));
    if !focused {
        resp.request_focus();
    } else if !resp.has_focus() {
        let text = text.trim();
        let old = h.scene().shapes.iter().find_map(|s| s.group_path().into_iter().find(|l| l.id == id)).map(|l| l.name).unwrap_or_default();
        if !ui.input(|i| i.key_pressed(egui::Key::Escape)) && text != old {
            h.checkpoint();
            h.scene_mut().rename_group(id, text);
            h.touch();
        }
        return;
    }
    h.ed_mut().groups.naming = Some((id, text, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_texts_are_cut_to_one_line() {
        assert_eq!(short("  one\ntwo"), "one");
        assert_eq!(short(&"ż".repeat(40)).chars().count(), 24);
        assert_eq!(short(""), "");
    }
}

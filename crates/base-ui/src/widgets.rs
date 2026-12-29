//! Small widgets of the interface: icon buttons, toggles for windows and the hints of a scrolled icon strip.
use crate::{icons, theme};
use egui::{Color32, RichText};

/// The colour of the work area in the bar of a preview: the label, the colour button and, while a colour of one's own is set,
/// **Automatic** that goes back to `auto`. True when the colour changed.
pub fn area_colour(ui: &mut egui::Ui, label: &str, colour: &mut Option<[u8; 4]>, auto: Color32) -> bool {
    let mut changed = false;
    ui.label(label);
    let mut c = colour.map_or(auto, |c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
    if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::Opaque).changed() {
        *colour = Some(c.to_srgba_unmultiplied());
        changed = true;
    }
    if colour.is_some() && ui.small_button(crate::i18n::tr("Automatic")).on_hover_text(crate::i18n::tr("Back to the automatic colour")).clicked() {
        *colour = None;
        changed = true;
    }
    changed
}

/// Double chevrons at the top and / or bottom edge of a scrolled icon strip when more icons lie beyond it.
pub fn scroll_hints<R>(ui: &egui::Ui, out: &egui::scroll_area::ScrollAreaOutput<R>) {
    let view = out.inner_rect;
    let (up, down) = (out.state.clamped_offset().y > 1.0, out.state.clamped_offset().y + view.height() < out.content_size.y - 1.0);
    for (show, name, top) in [(up, "chevrons-up", true), (down, "chevrons-down", false)] {
        if !show {
            continue;
        }
        let h = 16.0;
        let rect = if top {
            egui::Rect::from_min_size(view.left_top(), egui::vec2(view.width(), h))
        } else {
            egui::Rect::from_min_size(egui::pos2(view.left(), view.bottom() - h), egui::vec2(view.width(), h))
        };
        let painter = ui.painter().with_clip_rect(view);
        painter.rect_filled(rect, 0.0, theme::panel().gamma_multiply(0.92));
        icons::paint(ui, egui::Rect::from_center_size(rect.center(), egui::vec2(h - 2.0, h - 2.0)), name, theme::accent());
    }
}

/// Text button for a window that can be open or closed: light blue while it is open.
pub fn window_toggle(ui: &mut egui::Ui, text: &str, tip: &str, open: bool, enabled: bool) -> bool {
    let btn = if open {
        egui::Button::new(RichText::new(text).color(Color32::WHITE)).fill(Color32::from_rgb(0x3f, 0xa9, 0xf5))
    } else {
        egui::Button::new(text)
    };
    ui.add_enabled(enabled, btn).on_hover_text(tip).clicked()
}

/// A button that applies what was set (Apply): green with white text, as in every window of the programs.
pub fn apply_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(apply_widget(None, text))
}

/// The same with an icon before the text.
pub fn apply_widget<'a>(icon: Option<&'static str>, text: &str) -> egui::Button<'a> {
    let label = egui::RichText::new(text).color(egui::Color32::WHITE);
    match icon {
        Some(i) => egui::Button::image_and_text(crate::icons::slot(Some(i), egui::Color32::WHITE), label),
        None => egui::Button::new(label),
    }
    .fill(crate::window::SAVE_GREEN)
}

/// An option shown as a button (in the bars of the previews): light blue while it is on, as the button of a window that is open;
/// a click turns it on or off. True when it changed.
pub fn toggle(ui: &mut egui::Ui, on: &mut bool, text: &str, tip: &str) -> bool {
    let mut r = window_toggle_response(ui, text, *on);
    if !tip.is_empty() {
        r = r.on_hover_text(tip);
    }
    if r.clicked() {
        *on = !*on;
        return true;
    }
    false
}

fn window_toggle_response(ui: &mut egui::Ui, text: &str, on: bool) -> egui::Response {
    let btn = if on { egui::Button::new(RichText::new(text).color(Color32::WHITE)).fill(Color32::from_rgb(0x3f, 0xa9, 0xf5)) } else { egui::Button::new(text) };
    ui.add(btn)
}

/// An icon button that stays highlighted while `on`.
pub fn toggle_icon(ui: &mut egui::Ui, icon: &str, tip: &str, on: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    if on {
        ui.painter().rect_filled(rect, 6.0, theme::accent().gamma_multiply(0.3));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, theme::panel_dark());
    }
    icons::paint(ui, rect.shrink(5.6), icon, if on { theme::accent() } else { theme::text() });
    resp.on_hover_text(tip).clicked()
}

/// A square icon-only button with a tooltip; greyed out and inert when `on` is false.
pub fn icon_button(ui: &mut egui::Ui, icon: &str, tip: &str, on: bool, size: f32) -> bool {
    icon_button_ink(ui, icon, tip, on, size, theme::text())
}

pub fn icon_button_ink(ui: &mut egui::Ui, icon: &str, tip: &str, on: bool, size: f32, color: Color32) -> bool {
    let sense = if on { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), sense);
    if on && resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, theme::panel_dark());
    }
    let ink = if on { color } else { color.gamma_multiply(0.35) };
    icons::paint(ui, rect.shrink(size * 0.2), icon, ink);
    let resp = resp.on_hover_text(tip);
    ui.add_space(2.0);
    on && resp.clicked()
}


/// A small heading with an icon, above a group of controls (the sections of the Properties tab).
pub fn section_title(ui: &mut egui::Ui, icon: &str, title: &str) {
    ui.horizontal(|ui| {
        ui.add(icons::slot(Some(icon), theme::text_dim()));
        ui.label(RichText::new(title).strong().color(theme::text_dim()));
    });
    ui.add_space(2.0);
}

/// Buttons of one size in rows of three, as a table: (label, tooltip, icon). Returns the index of the clicked one.
pub fn button_grid(ui: &mut egui::Ui, id: &str, cells: &[(&str, &str, &str)]) -> Option<usize> {
    let mut clicked = None;
    let bw = (ui.available_width() - 12.0) / 3.0;
    egui::Grid::new(id).num_columns(3).spacing([6.0, 6.0]).show(ui, |ui| {
        for (i, (label, tip, icon)) in cells.iter().enumerate() {
            let btn = egui::Button::image_and_text(icons::slot(Some(icon), theme::text()), *label).truncate();
            if ui.add_sized([bw, 24.0], btn).on_hover_text(*tip).clicked() {
                clicked = Some(i);
            }
            if i % 3 == 2 {
                ui.end_row();
            }
        }
    });
    clicked
}

/// A row of widgets in the middle of the available width. The width of the row is measured while it is drawn and used
/// for the next frame (the first frame has the row at the left), so any widgets work, not only text buttons.
pub fn centered_row(ui: &mut egui::Ui, id_salt: &str, add: impl FnOnce(&mut egui::Ui)) {
    let id = ui.scope_id().with(("centered_row", id_salt));
    let known: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
    let pad = if known > 0.0 { ((ui.available_width() - known) / 2.0).max(0.0) } else { 0.0 };
    let mut start = 0.0;
    let mut end = 0.0;
    ui.horizontal(|ui| {
        ui.add_space(pad);
        start = ui.cursor().min.x;
        add(ui);
        end = ui.min_rect().max.x;
    });
    let width = (end - start).max(0.0);
    if (width - known).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, width));
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod centered_row_tests {
    use super::*;

    #[test]
    fn the_row_moves_to_the_middle_once_its_width_is_known() {
        let ctx = egui::Context::default();
        let mut left = vec![];
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    centered_row(ui, "t", |ui| {
                        let r = ui.button("A button");
                        left.push(r.rect.min.x);
                    });
                });
            });
            out.textures_delta.clear();
        }
        assert!(left[2] > left[0] + 10.0, "{left:?}");
        assert!((left[2] - left[1]).abs() < 1.0 || left[1] > left[0], "{left:?}");
    }
}

/// Which edge of a panel is the one that is dragged to resize it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

/// The stroke of a line that can be dragged: thin and dim at rest, red and thicker under the pointer or while it is dragged.
pub fn drag_line_stroke(hot: bool) -> egui::Stroke {
    if hot {
        egui::Stroke::new(3.0, Color32::from_rgb(0xe0, 0x30, 0x30))
    } else {
        egui::Stroke::new(1.0, theme::border())
    }
}

/// Lights up the dragged edge of a resizable panel (red and thicker) while the pointer is on it or drags it, so it is
/// clear that the line moves. Call it with the rectangle of the panel after it was shown.
pub fn panel_edge_highlight(ctx: &egui::Context, panel: egui::Rect, edge: Edge) {
    let id = egui::Id::unique(("panel_edge_hot", edge as u8));
    let line = match edge {
        Edge::Left => [panel.left_top(), panel.left_bottom()],
        Edge::Right => [panel.right_top(), panel.right_bottom()],
        Edge::Top => [panel.left_top(), panel.right_top()],
        Edge::Bottom => [panel.left_bottom(), panel.right_bottom()],
    };
    let (pointer, down) = ctx.input(|i| (i.pointer.hover_pos().or(i.pointer.latest_pos()), i.pointer.primary_down()));
    let near = pointer.is_some_and(|p| {
        let (across, along) = match edge {
            Edge::Left | Edge::Right => ((p.x - line[0].x).abs(), p.y >= panel.top() && p.y <= panel.bottom()),
            Edge::Top | Edge::Bottom => ((p.y - line[0].y).abs(), p.x >= panel.left() && p.x <= panel.right()),
        };
        across <= 5.0 && along
    });
    let was: bool = ctx.data(|d| d.get_temp(id)).unwrap_or(false);
    // Once the drag has begun on the edge it stays lit until the button is released, wherever the pointer goes.
    let hot = (near && !crate::window::pointer_over_window(ctx)) || (was && down);
    ctx.data_mut(|d| d.insert_temp(id, hot));
    if hot {
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::unique("panel_edge_line")));
        painter.line_segment(line, drag_line_stroke(true));
    }
}

/// A horizontal line between two parts of a tab (a list above, its properties below) that is dragged up and down. The
/// height of the part above is kept in `height`; the line is red and thicker under the pointer.
pub fn horizontal_splitter(ui: &mut egui::Ui, id_salt: &str, height: &mut f32, min: f32, max: f32) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 9.0), egui::Sense::drag());
    if resp.dragged() {
        *height = (*height + resp.drag_delta().y).clamp(min, max.max(min));
    }
    let hot = resp.hovered() || resp.dragged();
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    let _ = id_salt;
    let y = rect.center().y;
    ui.painter().line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], drag_line_stroke(hot));
}

/// A scrolled list with a draggable line under it (the part below keeps the rest of the tab). The height of the list is
/// kept for the session; the line is red and thicker under the pointer.
pub fn list_with_splitter<R>(ui: &mut egui::Ui, id_salt: &str, default_height: f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let id = ui.scope_id().with(("list_height", id_salt));
    let mut h: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(default_height);
    let max = (ui.ctx().content_rect().height() - 260.0).max(120.0);
    h = h.clamp(60.0, max);
    let out = egui::ScrollArea::vertical().id_salt(id_salt).max_height(h).auto_shrink([false, true]).show(ui, add).inner;
    horizontal_splitter(ui, id_salt, &mut h, 60.0, max);
    ui.data_mut(|d| d.insert_temp(id, h));
    out
}

/// A row of a list of layers: the name on the left (cut short with … when it is too long, whole under the pointer) and the
/// number of shapes on the right, at the same place in every row, over the rest of the width of the line.
pub fn layer_button(ui: &mut egui::Ui, selected: bool, name: &str, count: usize) -> egui::Response {
    let size = egui::vec2(ui.available_width().max(60.0), 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let mut cut = false;
    if ui.is_rect_visible(rect) {
        let v = ui.style().interact_selectable(&resp, selected);
        // As the tabs and the lists write it: the accent colour of `v` cannot be read on the fill of a selected row, which is made of it.
        let ink = theme::text();
        if selected || resp.hovered() || resp.has_focus() {
            ui.painter().rect(rect, v.corner_radius, v.weak_bg_fill, v.bg_stroke, egui::StrokeKind::Inside);
        }
        let font = egui::TextStyle::Button.resolve(ui.style());
        let pad = 6.0;
        let number = ui.painter().layout_no_wrap(count.to_string(), font.clone(), if selected { ink } else { theme::text_dim() });
        // The numbers take the width of three digits: the names end at the same place in every row.
        let column = number.size().x.max(ui.fonts_mut(|f| f.glyph_width(&font, '0')) * 3.0);
        let at = egui::pos2(rect.right() - pad - number.size().x, rect.center().y - number.size().y / 2.0);
        ui.painter().galley(at, number, ink);
        let room = (rect.width() - 3.0 * pad - column).max(10.0);
        let mut job = egui::text::LayoutJob::single_section(name.to_string(), egui::TextFormat::simple(font, ink));
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
        let galley = ui.painter().layout_job(job);
        cut = galley.elided;
        ui.painter().galley(egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, ink);
    }
    let tip = crate::i18n::tr("Shapes on this layer");
    if cut { resp.on_hover_text(format!("{name}\n{tip}: {count}")) } else { resp.on_hover_text(format!("{tip}: {count}")) }
}

/// The colour of a layer in its row of the list, with a line round it: a black pen would not be seen on a dark panel.
pub fn colour_swatch(ui: &mut egui::Ui, colour: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter().rect(rect, 3.0, colour, egui::Stroke::new(1.0, theme::text_dim()), egui::StrokeKind::Inside);
}

/// `h:mm:ss` for a time in seconds.
pub fn fmt_time(s: f64) -> String {
    let s = if s.is_finite() && s > 0.0 { s as u64 } else { 0 };
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn variable_names_id() -> egui::Id {
    egui::Id::unique("base_ui_show_variable_names")
}

/// Tell the label widgets whether the names of variables are to be shown (the view option *Show variable names*).
pub fn set_show_variable_names(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(variable_names_id(), on));
}

/// A label for a field that has a variable for the own G-code. With the view option *Show variable names* on, the name stands
/// beside the label in italics and brackets, for example *(tool_diameter)*; a click copies `{tool_diameter}` to the clipboard.
pub fn var_label(ui: &mut egui::Ui, text: impl Into<String>, var: &str) -> egui::Response {
    let text: String = text.into();
    let on = ui.ctx().data(|d| d.get_temp::<bool>(variable_names_id())).unwrap_or(false);
    if !on {
        return ui.label(text);
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(text);
        let r = ui.add(egui::Label::new(RichText::new(format!("({var})")).italics().small().color(theme::text_dim())).sense(egui::Sense::click()));
        let r = r.on_hover_text(format!("{{{var}}}")).on_hover_cursor(egui::CursorIcon::PointingHand);
        if r.clicked() {
            ui.ctx().copy_text(format!("{{{var}}}"));
        }
        r
    })
    .inner
}

#[cfg(test)]
mod var_label_tests {
    use super::*;

    fn texts(on: bool) -> Vec<String> {
        let ctx = egui::Context::default();
        set_show_variable_names(&ctx, on);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            var_label(ui, "Diameter", "tool_diameter");
        });
        out.textures_delta.clear();
        out.shapes.iter().filter_map(|s| if let egui::epaint::Shape::Text(t) = &s.shape { Some(t.galley.text().to_string()) } else { None }).collect()
    }

    #[test]
    fn the_name_of_the_variable_is_shown_only_when_asked() {
        let off = texts(false);
        assert!(off.iter().any(|t| t == "Diameter") && !off.iter().any(|t| t.contains("tool_diameter")), "{off:?}");
        let on = texts(true);
        assert!(on.iter().any(|t| t == "Diameter") && on.iter().any(|t| t == "(tool_diameter)"), "{on:?}");
    }
}

/// A message of the program: it can be selected with the mouse, and the right button copies all of it.
pub fn message(ui: &mut egui::Ui, text: impl Into<egui::RichText>) -> egui::Response {
    let text: egui::RichText = text.into();
    let plain = text.text().to_string();
    let r = ui.add(egui::Label::new(text).selectable(true));
    r.context_menu(|ui| {
        if ui.button(crate::i18n::tr("Copy")).clicked() {
            ui.ctx().copy_text(plain.clone());
            ui.close();
        }
    });
    r
}

#[cfg(test)]
mod area_colour_tests {
    use super::*;

    fn texts(colour: &mut Option<[u8; 4]>) -> Vec<String> {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.horizontal(|ui| area_colour(ui, "Paper colour", colour, Color32::WHITE));
        });
        out.textures_delta.clear();
        out.shapes.iter().filter_map(|s| if let egui::epaint::Shape::Text(t) = &s.shape { Some(t.galley.text().to_string()) } else { None }).collect()
    }

    #[test]
    fn the_preview_colour_is_the_drawing_one_until_one_is_chosen() {
        let mut g = crate::editor::GridPrefs::default();
        assert_eq!(g.preview_fill(false), g.bed_fill(false));
        g.preview_color = Some([10, 20, 30, 255]);
        assert_eq!(g.preview_fill(true), Color32::from_rgb(10, 20, 30));
        // Automatic is offered only while a colour of one's own is set.
        assert!(!texts(&mut None).iter().any(|t| t == "Automatic"));
        assert!(texts(&mut Some([1, 2, 3, 255])).iter().any(|t| t == "Automatic"));
        // A file of an earlier version has no preview colour.
        let old: crate::editor::GridPrefs = serde_json::from_str(r#"{"main_color":[1,1,1,255],"minor_on":false,"minor_mm":2.0,"minor_color":[1,1,1,255]}"#).unwrap();
        assert_eq!(old.preview_color, None);
    }
}

#[cfg(test)]
mod toggle_tests {
    #[test]
    fn a_toggle_turns_the_option_over_when_clicked() {
        let ctx = egui::Context::default();
        let mut on = false;
        let frame = |events: Vec<egui::Event>, on: &mut bool| {
            let mut changed = false;
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                changed = super::toggle(ui, on, "Dimensions", "");
            });
            out.textures_delta.clear();
            changed
        };
        frame(vec![], &mut on);
        let at = ctx.viewport(|v| v.prev_pass.widgets.layers().flat_map(|(_, w)| w.iter().map(|w| w.rect)).next()).unwrap().center();
        let press = |d: bool| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: d, modifiers: Default::default() };
        frame(vec![egui::Event::PointerMoved(at)], &mut on);
        assert!(frame(vec![press(true), press(false)], &mut on));
        assert!(on);
    }
}

/// The width of the column of the labels in Program options: the same in every part, so that the fields of the parts line up.
pub const OPTIONS_LABEL_W: f32 = 180.0;

/// One part of Program options: a grid of two columns (label, field) with the labels as wide as in the other parts.
pub fn options_grid<R>(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Grid::new(id).num_columns(2).spacing([12.0, 8.0]).min_col_width(OPTIONS_LABEL_W).show(ui, add).inner
}

/// The line between two parts of Program options.
pub fn options_line(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}

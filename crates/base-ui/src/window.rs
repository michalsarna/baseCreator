//! The application draws its own window frame: no system title bar and no rounded corners. A flat bar on top
//! carries the icon, the title and the minimise / maximise / close buttons, and doubles as the drag handle.
//! Also the pop-up windows and the coloured buttons every window uses.
use crate::i18n::tr;
use crate::{icons, theme};
use egui::{Color32, CursorIcon, Id, Pos2, Rect, Sense, Stroke, ViewportCommand};

const BAR_H: f32 = 32.0;
const BTN_W: f32 = 46.0;
/// Width of the invisible strip along the window edge that starts a resize.
const EDGE: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// One flat button of the title bar, drawn with a few lines so it needs no font or icon.
fn caption_button(ui: &mut egui::Ui, rect: Rect, id: &str, glyph: Glyph, tip: &str) -> bool {
    let r = ui.interact(rect, Id::unique(id), Sense::click());
    let close = glyph == Glyph::Close;
    if r.hovered() {
        let fill = if close { Color32::from_rgb(0xe8, 0x11, 0x23) } else { theme::text().gamma_multiply(0.12) };
        ui.painter().rect_filled(rect, 0.0, fill);
    }
    let ink = if close && r.hovered() { Color32::WHITE } else { theme::text() };
    let st = Stroke::new(1.2, ink);
    let c = rect.center();
    let h = 5.0;
    let p = ui.painter();
    match glyph {
        Glyph::Minimize => {
            p.line_segment([Pos2::new(c.x - h, c.y), Pos2::new(c.x + h, c.y)], st);
        }
        Glyph::Maximize => {
            p.rect_stroke(Rect::from_center_size(c, egui::vec2(2.0 * h, 2.0 * h)), 0.0, st, egui::StrokeKind::Middle);
        }
        Glyph::Restore => {
            let back = Rect::from_center_size(c + egui::vec2(1.5, -1.5), egui::vec2(2.0 * h - 2.0, 2.0 * h - 2.0));
            let front = Rect::from_center_size(c + egui::vec2(-1.0, 1.0), egui::vec2(2.0 * h - 2.0, 2.0 * h - 2.0));
            p.rect_stroke(back, 0.0, st, egui::StrokeKind::Middle);
            p.rect_filled(front, 0.0, if close && r.hovered() { Color32::TRANSPARENT } else { theme::panel() });
            p.rect_stroke(front, 0.0, st, egui::StrokeKind::Middle);
        }
        Glyph::Close => {
            p.line_segment([Pos2::new(c.x - h, c.y - h), Pos2::new(c.x + h, c.y + h)], st);
            p.line_segment([Pos2::new(c.x - h, c.y + h), Pos2::new(c.x + h, c.y - h)], st);
        }
    }
    r.on_hover_text(tip).clicked()
}

/// The bar across the top of the window. Returns true when the close button was clicked.
pub fn title_bar(ui: &mut egui::Ui, title: &str, logo: Option<&egui::TextureHandle>) -> bool {
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let frame = egui::Frame::new().fill(theme::panel_dark()).stroke(Stroke::new(1.0, theme::border()));
    let mut close = false;
    egui::Panel::top("title_bar").frame(frame).exact_size(BAR_H).show(ui, |ui| {
        let rect = ui.max_rect();
        let drag = ui.interact(rect, Id::unique("title_drag"), Sense::click_and_drag());
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        // Icon and title.
        let mut x = rect.left() + 10.0;
        if let Some(logo) = logo {
            let img = Rect::from_min_size(Pos2::new(x, rect.center().y - 9.0), egui::vec2(18.0, 18.0));
            ui.painter().image(logo.id(), img, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            x += 26.0;
        }
        ui.painter().text(Pos2::new(x, rect.center().y), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(13.0), theme::text());
        // Buttons on the right.
        let btn = |n: usize| Rect::from_min_size(Pos2::new(rect.right() - BTN_W * (n as f32 + 1.0), rect.top()), egui::vec2(BTN_W, rect.height()));
        if caption_button(ui, btn(0), "cap_close", Glyph::Close, &tr("Close")) {
            close = true;
        }
        let (g, tip) = if maximized { (Glyph::Restore, tr("Restore")) } else { (Glyph::Maximize, tr("Maximise")) };
        if caption_button(ui, btn(1), "cap_max", g, &tip) {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
        if caption_button(ui, btn(2), "cap_min", Glyph::Minimize, &tr("Minimise")) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    });
    close
}

/// Resizing by the window edges, which the missing system frame no longer offers.
pub fn window_edges(ctx: &egui::Context) {
    note_used(ctx);
    release_stuck_drag(ctx);
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
        return;
    }
    let screen = ctx.content_rect();
    // Thin outline so the flat window stays visible against the desktop.
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("window_outline")))
        .rect_stroke(screen, 0.0, Stroke::new(1.0, theme::border()), egui::StrokeKind::Inside);
    let Some(p) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let (l, r, t, b) = (p.x - screen.left() < EDGE, screen.right() - p.x < EDGE, p.y - screen.top() < EDGE, screen.bottom() - p.y < EDGE);
    use egui::ResizeDirection as D;
    let dir = match (l, r, t, b) {
        (true, _, true, _) => Some(D::NorthWest),
        (_, true, true, _) => Some(D::NorthEast),
        (true, _, _, true) => Some(D::SouthWest),
        (_, true, _, true) => Some(D::SouthEast),
        (true, ..) => Some(D::West),
        (_, true, ..) => Some(D::East),
        (_, _, true, _) => Some(D::North),
        (_, _, _, true) => Some(D::South),
        _ => None,
    };
    let Some(dir) = dir else { return };
    ctx.set_cursor_icon(match dir {
        D::North | D::South => CursorIcon::ResizeVertical,
        D::East | D::West => CursorIcon::ResizeHorizontal,
        D::NorthWest | D::SouthEast => CursorIcon::ResizeNwSe,
        D::NorthEast | D::SouthWest => CursorIcon::ResizeNeSw,
    });
    #[cfg(not(target_os = "macos"))]
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
    // macOS cannot start a system resize on a frameless window: grow or shrink from the right and bottom
    // edges by following the pointer instead.
    #[cfg(target_os = "macos")]
    {
        let id = Id::unique("edge_grab");
        if ctx.input(|i| i.pointer.primary_pressed()) && matches!(dir, D::East | D::South | D::SouthEast) {
            let grab = egui::vec2(screen.right() - p.x, screen.bottom() - p.y);
            ctx.data_mut(|d| d.insert_temp(id, (matches!(dir, D::East | D::SouthEast), matches!(dir, D::South | D::SouthEast), grab)));
        }
    }
}

/// Continue a resize started on the right or bottom edge (macOS).
#[cfg(target_os = "macos")]
pub fn window_edge_drag(ctx: &egui::Context) {
    window_edge_drag_min(ctx, egui::vec2(900.0, 560.0));
}

/// The same for a window that may be as small as `min`.
#[cfg(target_os = "macos")]
pub fn window_edge_drag_min(ctx: &egui::Context, min: egui::Vec2) {
    // Each window (viewport) has its own grab.
    let id = Id::unique(("edge_grab", ctx.viewport_id()));
    let Some((east, south, grab)) = ctx.data(|d| d.get_temp::<(bool, bool, egui::Vec2)>(id)) else { return };
    let (down, pos) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
    let (Some(p), true) = (pos, down) else {
        ctx.data_mut(|d| d.remove_temp::<(bool, bool, egui::Vec2)>(id));
        return;
    };
    let size = ctx.content_rect().size();
    let w = if east { p.x + grab.x } else { size.x };
    let h = if south { p.y + grab.y } else { size.y };
    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(w.max(min.x), h.max(min.y))));
}

/// A window of its own (a tab taken out, the camera view) in the style of the main window: no frame of the system (so no
/// rounded corners), the same bar across the top with the icon, the title and the buttons, and resizing by the edges. The
/// window is opened with [`own_window_builder`]; call this first in its ui. True when its close button was clicked.
pub fn own_window(ui: &mut egui::Ui, title: &str, logo: Option<&egui::TextureHandle>, min: egui::Vec2) -> bool {
    let ctx = ui.ctx().clone();
    let close = title_bar(ui, title, logo);
    window_edges(&ctx);
    #[cfg(target_os = "macos")]
    window_edge_drag_min(&ctx, min);
    #[cfg(not(target_os = "macos"))]
    let _ = min;
    close
}

/// The builder of such a window: without the frame of the system.
pub fn own_window_builder(title: &str) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default().with_title(title).with_decorations(false)
}

/// Which window of its own (a tab taken out, the camera view) the person used last: now, and before the press that is being handled
/// (a press in the main window ends it, and a button there must still know what was in front when it was pressed). A window that is no
/// longer drawn is forgotten.
#[derive(Clone, Copy, Default)]
struct LastUsed {
    now: Option<egui::ViewportId>,
    before: Option<egui::ViewportId>,
    /// The window `now` was drawn since the last frame of the main window.
    drawn: bool,
}

impl LastUsed {
    /// The window `id` is drawn; a button was pressed in it, or it has just got the focus.
    fn note(&mut self, id: egui::ViewportId, pressed: bool, focused: bool) {
        if id == egui::ViewportId::ROOT {
            if !std::mem::take(&mut self.drawn) {
                self.now = None;
            }
            if pressed {
                self.before = self.now.take();
            }
        } else {
            if pressed || focused {
                self.now = Some(id);
            }
            self.drawn |= self.now == Some(id);
        }
    }
}

fn last_used<R>(ctx: &egui::Context, f: impl FnOnce(&mut LastUsed) -> R) -> R {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default(Id::unique("own_window_used_last"))))
}

/// Called for every window, every frame (through [`window_edges`], which the main window calls before it draws its buttons).
fn note_used(ctx: &egui::Context) {
    let id = ctx.viewport_id();
    let (pressed, focused) = ctx.input(|i| (i.pointer.any_pressed(), i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true)))));
    last_used(ctx, |l| l.note(id, pressed, focused));
}

/// The window of its own that the person used last, if it was not the main window. Also asked by a button of the main window: what
/// counts is what was in front when the button was pressed.
fn used_last(ctx: &egui::Context) -> Option<egui::ViewportId> {
    let by_button = ctx.input(|i| i.pointer.any_released());
    last_used(ctx, |l| if by_button { l.before } else { l.now })
}

/// Is the window `id` the one that is being used now?
pub fn in_use(ctx: &egui::Context, id: egui::ViewportId) -> bool {
    last_used(ctx, |l| l.now) == Some(id)
}

/// The button of a window of its own that is open: the window comes to the front, or `true` when it is the one used last: close it.
pub fn close_or_raise(ctx: &egui::Context, id: egui::ViewportId) -> bool {
    if used_last(ctx) == Some(id) {
        return true;
    }
    ctx.send_viewport_cmd_to(id, ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd_to(id, ViewportCommand::Focus);
    last_used(ctx, |l| (l.now, l.drawn) = (Some(id), true));
    false
}

/// The main window comes to the front; `true` when it was there already (no window of its own was used last).
pub fn main_window_in_front(ctx: &egui::Context) -> bool {
    if used_last(ctx).is_none() {
        return true;
    }
    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, ViewportCommand::Focus);
    last_used(ctx, |l| (l.now, l.before) = (None, None));
    false
}

/// The bar behind a title line: its place among the shapes of the window, its bottom edge and how opaque the window is (it fades in).
#[derive(Clone, Copy)]
struct TitleBar {
    shape: egui::layers::ShapeIdx,
    bottom: f32,
    opacity: f32,
}

/// Every window with a title line ([`mini_title`]) calls this right after it was shown, with its response: the bar behind the title is
/// filled with the colour of the scheme from edge to edge (only now the width of the window is known), and the window moves by what
/// the title was dragged by in this frame.
pub fn finish_title(ctx: &egui::Context, window: &egui::Response) {
    let layer = window.layer_id;
    let key = Id::unique(("title_bar", layer.id));
    if let Some(bar) = ctx.data(|d| d.get_temp::<TitleBar>(key)) {
        ctx.data_mut(|d| d.remove::<TitleBar>(key));
        let inside = window.rect.shrink(ctx.global_style().visuals.window_stroke.width);
        let mut p = ctx.layer_painter(layer);
        p.set_opacity(bar.opacity);
        p.set(bar.shape, egui::Shape::rect_filled(Rect::from_min_max(inside.min, Pos2::new(inside.right(), bar.bottom)), 0.0, theme::accent()));
    }
    move_by_title(ctx, layer);
}

/// Move the window of `layer` by what its title line was dragged by in this frame.
fn move_by_title(ctx: &egui::Context, layer: egui::LayerId) {
    let key = Id::unique(("title_drag", layer.id));
    let Some(delta) = ctx.data_mut(|d| d.remove_temp::<egui::Vec2>(key)) else { return };
    if let Some(mut state) = egui::AreaState::load(ctx, layer.id) {
        state.set_left_top_pos(state.left_top_pos() + delta);
        ctx.memory_mut(|m| m.areas_mut().set_state(layer, state));
    }
}

/// The title line of every window inside the program: a bar in the colour of the scheme with small text and a small close button, and the
/// handle that moves the window. `extra` adds widgets next to the close button, right-aligned. The first thing in the window; the window
/// calls [`finish_title`] after it was shown.
pub fn mini_title(ui: &mut egui::Ui, title: &str, open: &mut bool, extra: impl FnOnce(&mut egui::Ui)) {
    // The title line is the handle of the window: dragging it moves the window (a window that is not movable by its body, see
    // `popup_at`). The handle lies under the buttons of the line, which take their own clicks.
    let line = Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), 22.0));
    let layer = ui.layer_id();
    let grab = ui.interact(line, Id::unique(("title_grab", layer)), Sense::drag());
    if grab.dragged() {
        // The window writes its own place when it is done with the frame, so the move is made after it (`move_by_title`).
        let key = Id::unique(("title_drag", layer.id));
        let delta = grab.drag_delta();
        ui.ctx().data_mut(|d| *d.get_temp_mut_or_insert_with(key, || egui::Vec2::ZERO) += delta);
    }
    let ink = theme::accent_ink();
    // The bar lies under the words; it is filled in when the window has its width. A window that is only measured has none.
    let shape = ui.painter().add(egui::Shape::Noop);
    // Where the buttons of the line begin: left of it the line is the handle (the hand), over the buttons the pointer is the usual one.
    let mut buttons_left = f32::INFINITY;
    let row = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(egui::RichText::new(title).size(13.0).strong().color(ink));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, 3.0, ink.gamma_multiply(0.2));
            }
            icons::paint(ui, rect.shrink(3.0), "x", ink);
            if resp.on_hover_text(tr("Close")).clicked() {
                *open = false;
            }
            extra(ui);
            buttons_left = ui.min_rect().left();
        });
    });
    let over_buttons = ui.ctx().pointer_hover_pos().is_some_and(|p| p.x >= buttons_left - 2.0);
    if grab.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if grab.hovered() && !over_buttons {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    if ui.is_visible() {
        let bar = TitleBar { shape, bottom: row.response.rect.bottom() + 4.0, opacity: ui.opacity() };
        ui.ctx().data_mut(|d| d.insert_temp(Id::unique(("title_bar", layer.id)), bar));
    }
    // The gap between the bar and the content.
    let width = if ui.is_sizing_pass() { 0.0 } else { ui.available_width() };
    ui.allocate_space(egui::vec2(width, 6.0));
}

/// The red used for everything that deletes.
pub const DELETE_RED: egui::Color32 = egui::Color32::from_rgb(0xc0, 0x30, 0x30);

/// A "Delete" button: a bin icon and the text, both red.
pub fn delete_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    delete_button_enabled(ui, true, text)
}

pub fn delete_button_enabled(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    let ink = if enabled { DELETE_RED } else { DELETE_RED.gamma_multiply(0.4) };
    ui.add_enabled(enabled, egui::Button::image_and_text(icons::slot(Some("trash"), ink), egui::RichText::new(text).color(ink)))
}

pub const SAVE_GREEN: egui::Color32 = egui::Color32::from_rgb(0x2e, 0xa0, 0x4f);
/// The icon of a new project on the tool bar: a lighter blue than the import buttons, to read on dark schemes too.
pub const NEW_BLUE: egui::Color32 = egui::Color32::from_rgb(0x3b, 0x93, 0xf5);
/// The icon of opening a project on the tool bar.
pub const OPEN_ORANGE: egui::Color32 = egui::Color32::from_rgb(0xf0, 0x8c, 0x1e);
pub const IMPORT_BLUE: egui::Color32 = egui::Color32::from_rgb(0x2f, 0x6f, 0xc0);
/// A light (sky) blue: exporting, writing something out to a file of its own.
pub const EXPORT_SKY: egui::Color32 = egui::Color32::from_rgb(0x1f, 0x9b, 0xd7);
/// An orange: cancelling, leaving without keeping the changes.
pub const CANCEL_ORANGE: egui::Color32 = egui::Color32::from_rgb(0xe0, 0x7a, 0x1f);

fn filled_button(ui: &mut egui::Ui, enabled: bool, text: egui::RichText, fill: egui::Color32) -> egui::Response {
    ui.add_enabled(enabled, egui::Button::new(text.color(egui::Color32::WHITE)).fill(fill))
}

/// A green button: everything that saves.
pub fn save_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    save_button_enabled(ui, true, text)
}

pub fn save_button_enabled(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    filled_button(ui, enabled, egui::RichText::new(text), SAVE_GREEN)
}

/// A blue button: everything that imports or reads from a file.
pub fn import_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    filled_button(ui, true, egui::RichText::new(text), IMPORT_BLUE)
}

/// A light blue button: exporting to a file.
pub fn export_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    export_button_enabled(ui, true, text)
}

pub fn export_button_enabled(ui: &mut egui::Ui, enabled: bool, text: &str) -> egui::Response {
    filled_button(ui, enabled, egui::RichText::new(text), EXPORT_SKY)
}

/// An orange button: cancelling the changes.
pub fn cancel_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    filled_button(ui, true, egui::RichText::new(text), CANCEL_ORANGE)
}

/// A small red button with only the bin icon, for lists; `tip` says what it deletes.
pub fn delete_icon(ui: &mut egui::Ui, tip: &str) -> egui::Response {
    ui.add(egui::Button::image(icons::slot(Some("trash"), egui::Color32::WHITE)).fill(DELETE_RED)).on_hover_text(tip)
}

/// The size a widget may take to fill what is left of a window or a panel: everything that is available, less the spacing
/// of the layout that follows every widget. A widget of the full `available_size` makes the window grow by that spacing on
/// every frame, up to the size of the screen.
pub fn fill_size(ui: &egui::Ui) -> egui::Vec2 {
    let s = ui.spacing().item_spacing;
    (ui.available_size_before_wrap() - egui::vec2(0.0, s.y)).max(egui::vec2(1.0, 1.0))
}

/// The height a scrolling part may have when `total` (usually the height that is left of the window) also holds something under it
/// that [`bottom`] drew: `total`, less that part as it was the last time, less the spacing. A part of this height, with
/// `auto_shrink([false, false])`, fills the window down to what is drawn under it.
pub fn height_above(ui: &egui::Ui, id: &str, total: f32) -> f32 {
    let under = ui.ctx().data(|d| d.get_temp::<f32>(Id::unique(("bottom_height", id)))).unwrap_or(48.0);
    (total - under - ui.spacing().item_spacing.y).max(80.0)
}

/// Draw what stands under a part that fills the window ([`height_above`]); the height it takes is kept for the next frame.
pub fn bottom(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    let r = ui.scope(add);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(("bottom_height", id)), r.response.rect.height()));
}

/// The footer of a dialog: a horizontal line and then what `add` draws (messages, buttons), kept at the bottom of the window.
/// The page above it takes `height_above(ui, id, fill_size(ui).y)`.
pub fn footer(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    bottom(ui, id, |ui| {
        ui.separator();
        add(ui);
    });
}

/// A pop-up window in the common style: slim title line, close button, movable and resizable both ways.
/// `size` is the starting size; `open` is cleared by the close button.
pub fn popup<R>(ctx: &egui::Context, id: &str, title: &str, size: [f32; 2], open: &mut bool, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    popup_with(ctx, id, title, size, open, |_| {}, add)
}

/// A short warning in the middle of the window: the bar at the top in the colour of the scheme, the lines, and one blue button
/// across the whole bottom. True when it was closed, by the button or with Escape.
pub fn warning(ctx: &egui::Context, id: &str, title: &str, lines: &[String], button: &str) -> bool {
    let mut close = false;
    bar_window(ctx, id, title, |ui| {
        for l in lines {
            ui.add(egui::Label::new(l).wrap());
        }
        ui.add_space(4.0);
        close = ui.add_sized([ui.available_width(), 34.0], wide_button(button, BLUE)).clicked();
    });
    close || ctx.input(|i| i.key_pressed(egui::Key::Escape))
}

/// The blue of the buttons that go back without doing anything (*Cancel* of a warning).
pub const BLUE: Color32 = Color32::from_rgb(0x3f, 0xa9, 0xf5);

/// A button with white words on `fill`, for the bottom of a [`bar_window`].
pub fn wide_button(text: &str, fill: Color32) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong()).fill(fill)
}

/// A window in the middle of the window of the program, as [`warning`] has it: the bar at the top in the colour of the scheme with ⚠
/// and `title` (the handle of the window), and under it what `body` adds.
pub fn bar_window(ctx: &egui::Context, id: &str, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    const WIDTH: f32 = 460.0;
    let style = ctx.global_style();
    let round = style.visuals.window_corner_radius;
    let mut moved = egui::Vec2::ZERO;
    let shown = egui::Window::new(id)
        .title_bar(false)
        .frame(egui::Frame::window(&style).inner_margin(0))
        .resizable(false)
        .collapsible(false)
        .movable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            ui.set_width(WIDTH);
            ui.spacing_mut().item_spacing.y = 0.0;
            // The bar is the handle of the window, as in every window.
            let (bar, grab) = ui.allocate_exact_size(egui::vec2(WIDTH, 34.0), Sense::drag());
            moved = grab.drag_delta();
            ui.painter().rect_filled(bar, egui::CornerRadius { sw: 0, se: 0, ..round }, theme::accent());
            let words = egui::RichText::new(format!("⚠  {title}")).size(15.0).color(theme::accent_ink());
            ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink2(egui::vec2(12.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                ui.add(egui::Label::new(words).truncate().selectable(false));
            });
            egui::Frame::new().inner_margin(12).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                body(ui);
            });
        });
    if let (Some(r), true) = (shown, moved != egui::Vec2::ZERO) {
        let layer = r.response.layer_id;
        if let Some(mut state) = egui::AreaState::load(ctx, layer.id) {
            state.set_left_top_pos(state.left_top_pos() + moved);
            ctx.memory_mut(|m| m.areas_mut().set_state(layer, state));
        }
    }
}

/// Is the pointer over a window, a menu or another layer above the panels (and no button held)? The edge of a resizable panel
/// must not light up and take the drag then: the person is pointing at the window that covers it.
/// A drag whose release was missed (the button let go outside the window or over another window, or the window lost the focus
/// while the button was held) would go on: the object, the slider or the colour follows the pointer with no button pressed. Such a
/// drag is ended when nothing is pressed any more, or when the window loses the focus. Called every frame through `window_edges`.
pub fn release_stuck_drag(ctx: &egui::Context) {
    let (nothing_pressed, focus_lost) = ctx.input(|i| {
        (!i.pointer.any_down() && !i.pointer.any_released() && !i.pointer.any_pressed(), i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(false))))
    });
    if (nothing_pressed || focus_lost) && ctx.dragged_id().is_some() {
        ctx.stop_dragging();
    }
}

pub fn pointer_over_window(ctx: &egui::Context) -> bool {
    if ctx.input(|i| i.pointer.any_down()) {
        return false;
    }
    ctx.pointer_hover_pos().and_then(|p| ctx.layer_id_at(p)).is_some_and(|l| l.order != egui::Order::Background)
}

/// Like [`popup`], with icon buttons (or other small widgets) in the title line, next to the close button. They are added right
/// to left: the first one is the one at the right.
pub fn popup_with<R>(ctx: &egui::Context, id: &str, title: &str, size: [f32; 2], open: &mut bool, tools: impl FnOnce(&mut egui::Ui), add: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    popup_at(ctx, id, title, size, None, open, tools, add).map(|(r, _)| r)
}

/// [`popup_with`] that opens at `pos` (its top-left corner) when it is given, and also returns the rectangle of the window.
pub fn popup_at<R>(ctx: &egui::Context, id: &str, title: &str, size: [f32; 2], pos: Option<Pos2>, open: &mut bool, tools: impl FnOnce(&mut egui::Ui), add: impl FnOnce(&mut egui::Ui) -> R) -> Option<(R, Rect)> {
    popup_shown(ctx, id, title, size, pos, open, true, tools, add)
}

/// [`popup_at`] that is laid out without being seen when `shown` is false: nothing is drawn and nothing can be clicked, but the
/// content has its sizes (a window measures its content so, before it opens at the size that shows all of it).
#[allow(clippy::too_many_arguments)]
pub fn popup_shown<R>(ctx: &egui::Context, id: &str, title: &str, size: [f32; 2], pos: Option<Pos2>, open: &mut bool, shown: bool, tools: impl FnOnce(&mut egui::Ui), add: impl FnOnce(&mut egui::Ui) -> R) -> Option<(R, Rect)> {
    if !*open {
        return None;
    }
    let mut frame = egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 8 });
    if !shown {
        frame = frame.fill(egui::Color32::TRANSPARENT).stroke(egui::Stroke::NONE).shadow(egui::epaint::Shadow::NONE);
    }
    let pos = pos.unwrap_or_else(|| ctx.content_rect().center() - egui::vec2(size[0], size[1]) / 2.0);
    let mut keep = true;
    let r = egui::Window::new(id)
        .title_bar(false)
        .frame(frame)
        .collapsible(false)
        .default_size(size)
        .default_pos(pos)
        .resizable(shown)
        .interactable(shown)
        // Moved by its title line only (see `mini_title`), never by its body.
        .movable(false)
        .show(ctx, |ui| {
            if !shown {
                ui.set_invisible();
            }
            mini_title(ui, title, &mut keep, tools);
            let r = add(ui);
            // Take the rest of the size the window was given, so it keeps a height taller than its content. Only when there is
            // a rest: content that fills the window (a picture) leaves none, and an empty space taken then still adds the gap
            // between items under it, which made the window taller by that gap at every frame, up to the height of the screen.
            let rest = ui.available_size_before_wrap();
            if rest.y > 0.0 {
                ui.allocate_space(rest.max(egui::Vec2::ZERO));
            }
            r
        });
    if !keep {
        *open = false;
    }
    if let Some(r) = &r {
        finish_title(ctx, &r.response);
    }
    r.and_then(|r| r.inner.map(|i| (i, r.response.rect)))
}

/// A window that shrinks to the picture it shows: the picture is fitted to the window, so a window of another shape than the
/// picture has an empty strip beside it or under it. The drawing code of the picture reports that strip in `slack`; once
/// the mouse is let go the window is made smaller by it. (A window of egui cannot be resized from code: it is opened again
/// under a new id, at the same place, with the new size.)
#[derive(Clone, Debug, Default)]
pub struct FitWindow {
    generation: u32,
    pos: Option<Pos2>,
    size: Option<[f32; 2]>,
    /// The empty width and height beside and under the picture, set by [`FitWindow::measure`].
    pub slack: egui::Vec2,
    under: Option<f32>,
}

/// An empty strip thinner than this is left alone (rounding, the border of the picture).
const SLACK_MIN: f32 = 3.0;
/// The smallest window the fitting makes.
const FIT_MIN: [f32; 2] = [240.0, 160.0];

impl FitWindow {
    /// The id of the window: the same as long as it keeps its size.
    pub fn id(&self, base: &str) -> String {
        format!("{base}_{}", self.generation)
    }

    /// Where the window opens, if it was moved by a fitting.
    pub fn pos(&self) -> Option<Pos2> {
        self.pos
    }

    /// The size the window opens with: the fitted one, else `default`.
    pub fn size_or(&self, default: [f32; 2]) -> [f32; 2] {
        self.size.unwrap_or(default)
    }

    fn wanted(&self, ctx: &egui::Context, size: egui::Vec2, min: [f32; 2]) -> Option<egui::Vec2> {
        if ctx.input(|i| i.pointer.any_down()) {
            return None;
        }
        self.fitted(size, min)
    }

    /// The size a window of `size` shrinks to so that it holds just the picture (never smaller than `min`), if it is bigger
    /// than that by more than a few points. For windows of the system, whose resizing egui does not see: the caller waits until
    /// the user has let the edge go.
    pub fn fitted(&self, size: egui::Vec2, min: [f32; 2]) -> Option<egui::Vec2> {
        if self.slack.x < SLACK_MIN && self.slack.y < SLACK_MIN {
            return None;
        }
        let (dx, dy) = (self.slack.x.max(0.0), self.slack.y.max(0.0));
        let w = egui::vec2((size.x - dx).max(min[0]), (size.y - dy).max(min[1]));
        ((w - size).abs().max_elem() >= SLACK_MIN).then_some(w)
    }

    /// The height of what stands under the picture: measured by the last frame, `guess` before there was one.
    pub fn under(&self, guess: f32) -> f32 {
        self.under.unwrap_or(guess)
    }

    /// Call at the end of the content, after everything under the picture was drawn: `picture` is where the picture went and
    /// `slack_x` the empty width beside it (from [`fit_picture`]). What stands under the picture is measured, for the next
    /// frame, and what is left of the window is the empty strip under it.
    pub fn measure(&mut self, ui: &egui::Ui, picture: Rect, slack_x: f32) {
        // The cursor, not the used rectangle: in a panel that fills the window the used rectangle is the whole panel, and the empty
        // strip under the picture would count as something that stands under it (the picture then shrinks, frame by frame).
        self.under = Some((ui.cursor().top() - ui.spacing().item_spacing.y - picture.bottom()).max(0.0));
        self.slack = egui::vec2(slack_x, ui.available_height().max(0.0));
    }

    /// Call after the window was shown, with its rectangle: when it is bigger than the picture needs, it is opened again
    /// smaller at the next frame.
    pub fn settle(&mut self, ctx: &egui::Context, rect: Rect) {
        if let Some(w) = self.wanted(ctx, rect.size(), FIT_MIN) {
            self.generation += 1;
            self.pos = Some(rect.min);
            self.size = Some([w.x, w.y]);
            self.slack = egui::Vec2::ZERO;
            ctx.request_repaint();
        }
    }
}

/// A pop-up window of the common style that shrinks to its picture (see [`FitWindow`]).
pub fn popup_fit<R>(ctx: &egui::Context, id: &str, title: &str, size: [f32; 2], open: &mut bool, fit: &mut FitWindow, add: impl FnOnce(&mut egui::Ui, &mut FitWindow) -> R) -> Option<R> {
    let (id, size, pos) = (fit.id(id), fit.size_or(size), fit.pos());
    let r = popup_at(ctx, &id, title, size, pos, open, |_| {}, |ui| add(ui, fit));
    r.map(|(r, rect)| {
        fit.settle(ctx, rect);
        r
    })
}

/// The scale at which a picture of `size` fills what is left of the window (up as well as down), leaving `under` points of
/// height for what stands under it (a guess is enough: [`FitWindow::measure`] looks at what really is left), and the empty
/// width that remains beside it. The scale is rounded down to two decimals: a window being resized then makes the picture
/// jump by a small step now and then instead of changing its size by a hair at every frame (which looked like trembling).
pub fn fit_picture(ui: &egui::Ui, size: egui::Vec2, under: f32) -> (f32, f32) {
    let room = egui::vec2(ui.available_width().max(60.0), (ui.available_height() - under).max(60.0));
    let k = quantize_scale((room.x / size.x).min(room.y / size.y));
    (k, room.x - size.x * k)
}

/// A scale rounded down to a hundredth (a hair of tolerance, so that a window cut to the size of the picture keeps its scale).
pub fn quantize_scale(k: f32) -> f32 {
    ((k * 100.0 + 0.01).floor() / 100.0).max(0.01)
}

#[cfg(test)]
mod scale_tests {
    use super::*;

    #[test]
    fn the_window_of_its_own_used_last_is_known_until_a_press_in_the_main_window() {
        let (root, w) = (egui::ViewportId::ROOT, egui::ViewportId::from_hash_of("w"));
        let mut l = LastUsed::default();
        l.note(root, false, false);
        l.note(w, false, true);
        assert_eq!(l.now, Some(w), "it got the focus");
        l.note(root, false, false);
        l.note(w, false, false);
        l.note(root, true, false);
        assert_eq!((l.now, l.before), (None, Some(w)), "a button of the main window knows what was in front");
        l.note(w, true, false);
        assert_eq!(l.now, Some(w));
        // Closed: it is drawn no more, so it is no longer in front of anything.
        l.note(root, false, false);
        l.note(root, true, false);
        assert_eq!((l.now, l.before), (None, None));
    }

    #[test]
    fn the_scale_is_rounded_down_to_two_decimals_and_a_picture_cut_out_of_a_window_keeps_it() {
        assert_eq!(quantize_scale(1.2389), 1.23);
        assert_eq!(quantize_scale(0.5), 0.5);
        // A window shrunk by the empty strip is exactly as big as the picture: the same scale again, not one step less.
        for k in [0.37_f32, 0.83, 1.07, 2.5] {
            assert_eq!(quantize_scale(640.0 * k / 640.0), k, "{k}");
        }
    }
}

#[cfg(test)]
mod size_tests {
    use super::*;

    fn heights(content: impl Fn(&mut egui::Ui)) -> Vec<f32> {
        let ctx = egui::Context::default();
        let mut out = vec![];
        let mut open = true;
        for _ in 0..8 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))), ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                popup(ui.ctx(), "t", "Test", [600.0, 400.0], &mut open, |ui| content(ui));
            });
            o.textures_delta.clear();
            if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::unique(Some("t")))) {
                out.push(r.height());
            }
        }
        out
    }

    #[test]
    fn the_pointer_is_a_hand_over_the_title_line_and_the_usual_one_over_its_buttons() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut cursor = |pos: Option<egui::Pos2>| {
            let events = pos.map(egui::Event::PointerMoved).into_iter().collect();
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))), events, ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                popup(ui.ctx(), "t", "Test", [600.0, 400.0], &mut open, |_| {});
            });
            o.textures_delta.clear();
            o.platform_output.cursor_icon
        };
        for _ in 0..3 {
            cursor(None);
        }
        let win = ctx.memory(|m| m.area_rect(egui::Id::unique(Some("t")))).expect("the window");
        let (title, close) = (win.min + egui::vec2(200.0, 16.0), egui::pos2(win.max.x - 19.0, win.min.y + 16.0));
        cursor(Some(title));
        assert_eq!(cursor(Some(title)), CursorIcon::Grab);
        cursor(Some(close));
        assert_ne!(cursor(Some(close)), CursorIcon::Grab);
    }

    #[test]
    fn a_page_fills_the_window_down_to_its_footer_and_the_window_keeps_its_size() {
        let ctx = egui::Context::default();
        let mut open = true;
        let (mut page_bottom, mut foot_top, mut sizes) = (0.0, 0.0, vec![]);
        for _ in 0..10 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))), ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                popup(ui.ctx(), "t", "Test", [600.0, 400.0], &mut open, |ui| {
                    let h = height_above(ui, "t", fill_size(ui).y);
                    page_bottom = egui::ScrollArea::vertical().max_height(h).min_scrolled_height(h).auto_shrink([false, false]).show(ui, |ui| ui.label("page")).inner_rect.bottom();
                    footer(ui, "t", |ui| {
                        foot_top = ui.cursor().top();
                        let _ = ui.button("Save");
                    });
                });
            });
            o.textures_delta.clear();
            if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::unique(Some("t")))) {
                sizes.push((r.height(), r.bottom()));
            }
        }
        let (h, bottom) = sizes[9];
        assert!((h - sizes[3].0).abs() < 1.0 && h > 380.0, "the window keeps its size: {sizes:?}");
        // The footer is at the foot of the window: the button row ends a margin above the bottom edge.
        assert!(bottom - foot_top < 70.0, "footer top {foot_top}, window bottom {bottom}");
        assert!(foot_top - page_bottom < 20.0, "the page reaches the footer: {page_bottom} {foot_top}");
    }

    #[test]
    fn a_popup_is_moved_by_its_title_line_and_not_by_its_body() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut frame = |events: Vec<egui::Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0))), events, ..Default::default() };
            let mut o = ctx.run_ui(input, |ui| {
                popup(ui.ctx(), "t", "Test", [600.0, 400.0], &mut open, |ui| {
                    ui.label("body");
                });
            });
            o.textures_delta.clear();
        };
        let rect = |ctx: &egui::Context| ctx.memory(|m| m.area_rect(egui::Id::unique(Some("t")))).expect("the window");
        let press = |p: egui::Pos2, down: bool| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        for _ in 0..3 {
            frame(vec![]);
        }
        let start = rect(&ctx);
        // Drag by the body: nothing moves.
        let body = start.center();
        frame(vec![egui::Event::PointerMoved(body)]);
        frame(vec![press(body, true)]);
        for i in 1..=5 {
            frame(vec![egui::Event::PointerMoved(body + egui::vec2(10.0 * i as f32, 0.0))]);
        }
        frame(vec![press(body + egui::vec2(50.0, 0.0), false)]);
        frame(vec![]);
        assert_eq!(rect(&ctx).min, start.min, "the body does not move the window");
        // Drag by the title line: the window follows the pointer.
        let title = start.min + egui::vec2(120.0, 16.0);
        frame(vec![egui::Event::PointerMoved(title)]);
        frame(vec![press(title, true)]);
        for i in 1..=5 {
            frame(vec![egui::Event::PointerMoved(title + egui::vec2(10.0 * i as f32, 5.0 * i as f32))]);
        }
        frame(vec![press(title + egui::vec2(50.0, 25.0), false)]);
        frame(vec![]);
        let moved = rect(&ctx).min - start.min;
        assert!(moved.x > 30.0 && moved.y > 15.0, "the title line moves the window: {moved:?}");
        // And once the button is up it stays where it is, with the pointer still moving.
        let there = rect(&ctx).min;
        frame(vec![egui::Event::PointerMoved(title + egui::vec2(200.0, 200.0))]);
        frame(vec![]);
        assert_eq!(rect(&ctx).min, there);
    }

    #[test]
    fn a_popup_keeps_its_size_with_little_in_it_or_with_a_widget_that_fills_it() {
        let small = heights(|ui| {
            ui.label("hello");
        });
        assert!((small[7] - small[2]).abs() < 1.0 && small[7] > 350.0, "{small:?}");
        let filling = heights(|ui| {
            let (r, _) = ui.allocate_exact_size(fill_size(ui), egui::Sense::hover());
            ui.painter().rect_filled(r, 0.0, egui::Color32::RED);
        });
        assert!((filling[7] - filling[2]).abs() < 1.0, "{filling:?}");
        let list = heights(|ui| {
            egui::ScrollArea::vertical().max_height(fill_size(ui).y).auto_shrink([false, false]).show(ui, |ui| {
                for i in 0..100 {
                    ui.label(format!("{i}"));
                }
            });
        });
        assert!((list[7] - list[2]).abs() < 1.0, "{list:?}");
    }

    #[test]
    fn a_fit_window_shrinks_to_its_picture_and_then_stays() {
        let ctx = egui::Context::default();
        let mut fit = FitWindow::default();
        let mut open = true;
        let mut frame = |fit: &mut FitWindow| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1200.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                popup_fit(ui.ctx(), "pic", "Test", [900.0, 700.0], &mut open, fit, |ui, fit| {
                    let size = egui::vec2(320.0, 180.0);
                    let (k, slack_x) = fit_picture(ui, size, fit.under(30.0));
                    let (picture, _) = ui.allocate_exact_size(size * k, egui::Sense::hover());
                    ui.label("under the picture");
                    fit.measure(ui, picture, slack_x);
                });
            });
            out.textures_delta.clear();
        };
        for _ in 0..10 {
            frame(&mut fit);
        }
        assert!(fit.generation >= 1, "the window was never fitted");
        // The picture is 16:9: the window is no longer the 900 x 700 it was opened with.
        let last = fit.size.expect("a fitted size");
        assert!(last[1] < 600.0 && last[0] / last[1] < 2.2, "{last:?}");
        let g = fit.generation;
        for _ in 0..6 {
            frame(&mut fit);
        }
        assert!(fit.generation <= g + 1, "the window keeps being resized: {g} -> {}", fit.generation);
    }
}

#[cfg(test)]
mod stuck_drag_tests {
    use super::*;

    /// A drag goes on while the button is held; when the window loses the focus in the middle of it, it is ended.
    #[test]
    fn a_drag_ends_when_the_window_loses_the_focus() {
        let ctx = egui::Context::default();
        let at = egui::pos2(50.0, 50.0);
        let frame = |events: Vec<egui::Event>| {
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                release_stuck_drag(ui.ctx());
                ui.allocate_rect(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 200.0)), egui::Sense::drag());
            });
            out.textures_delta.clear();
        };
        frame(vec![egui::Event::PointerMoved(at)]);
        frame(vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }]);
        for i in 1..5 {
            frame(vec![egui::Event::PointerMoved(at + egui::vec2(i as f32 * 10.0, 0.0))]);
        }
        assert!(ctx.dragged_id().is_some(), "dragged while the button is held");
        frame(vec![egui::Event::WindowFocused(false)]);
        frame(vec![]);
        assert!(ctx.dragged_id().is_none(), "ended with the focus");
    }
}

#[cfg(test)]
mod title_bar_tests {
    use super::*;

    /// The rectangles filled with the accent colour of the scheme, in one frame of `add`.
    fn accent_bars(ctx: &egui::Context, add: impl FnMut(&egui::Context)) -> Vec<Rect> {
        let mut add = add;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1200.0, 900.0))), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| add(ui.ctx()));
        out.textures_delta.clear();
        out.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == theme::accent() => Some(r.rect),
            _ => None,
        }).collect()
    }

    /// The bar behind the title reaches from edge to edge of the window, also when the content is wider than the size the window opened
    /// with; a window that is only measured has no bar.
    #[test]
    fn the_title_bar_has_the_colour_of_the_scheme_from_edge_to_edge() {
        let ctx = egui::Context::default();
        for wide in [100.0, 700.0] {
            let (mut window, mut bars) = (Rect::NOTHING, vec![]);
            for _ in 0..60 {
                bars = accent_bars(&ctx, |ctx| {
                    let r = popup_at(ctx, &format!("w{wide}"), "Title", [300.0, 200.0], None, &mut true, |_| {}, |ui| {
                        ui.allocate_space(egui::vec2(wide, 40.0));
                    });
                    window = r.expect("the window is open").1;
                });
            }
            assert_eq!(bars.len(), 1, "one bar");
            let bar = bars[0];
            assert!(bar.left() - window.left() <= 1.5 && window.right() - bar.right() <= 1.5 && bar.top() - window.top() <= 1.5, "{bar:?} in {window:?}");
            assert!((20.0..45.0).contains(&bar.height()), "{bar:?}");
        }
        for _ in 0..3 {
            let bars = accent_bars(&ctx, |ctx| {
                popup_shown(ctx, "measured", "Title", [300.0, 200.0], None, &mut true, false, |_| {}, |_| {});
            });
            assert!(bars.is_empty(), "a measured window is not seen");
        }
    }
}

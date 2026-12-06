//! The window of Settings → Program options, the same in every program: the options scroll above a line with **Save** and
//! **Cancel** that stays at the bottom of the window. Most options act at once, so that their effect is seen; Cancel puts back
//! what they were when the window opened. The typeface and size of the G-code editor are only shown in the sample of the window
//! and taken by the editor when the window is saved or closed with its ×.
use crate::authorship_ui::{self, Person};
use crate::i18n::tr;
use egui::RichText;

/// How a frame of the window ended.
#[derive(Debug, PartialEq)]
pub enum OptionsEnd<S> {
    /// The window is open (or was not shown).
    Open,
    /// Save or ×: what was changed stays.
    Saved,
    /// Cancel: the program puts back its own options as they were when the window opened (they are given here); the
    /// author and the editor are put back by the window.
    Cancelled(S),
}

/// What the window keeps from when it opened.
#[derive(Clone)]
struct Before<S> {
    program: S,
    person: Person,
}

fn before_id(id: &str) -> egui::Id {
    egui::Id::unique(("program_options_before", id))
}

/// The height of the line with the buttons under the options.
const FOOTER: f32 = 38.0;
/// The frames the window is laid out unseen, measuring its content (the columns of the grids take their widths over a frame or
/// two), before it opens at the size that shows all of it.
const MEASURED_FRAMES: u8 = 3;

/// The size of the window while it is open: measured, then shown.
#[derive(Clone, Copy, Default)]
struct Fit {
    frames: u8,
    /// The size that shows the whole content (within the screen), once measured.
    size: Option<[f32; 2]>,
}

fn fit_id(id: &str) -> egui::Id {
    egui::Id::unique(("program_options_fit", id))
}

/// The size of a window whose content (scrolled) is `content` big, the window `window` big with `outside` taken by its title,
/// margins and buttons: the bigger of the two, within 92 % of the screen `screen`.
fn fitting(content: egui::Vec2, outside: egui::Vec2, window: egui::Vec2, screen: egui::Vec2) -> [f32; 2] {
    let want = (content + outside).max(window);
    let most = screen * 0.92;
    [want.x.min(most.x), want.y.min(most.y)]
}

/// Program options. `now` is the program's own options as they are (kept from the first frame the window is open, to be given
/// back on Cancel); `add` draws the options.
pub fn window<S: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: &str, size: [f32; 2], open: &mut bool, now: S, add: impl FnOnce(&mut egui::Ui)) -> OptionsEnd<S> {
    let key = before_id(id);
    if !*open {
        // Closed by the program: the next opening starts from what is there then.
        ctx.data_mut(|d| {
            d.remove::<Before<S>>(key);
            d.remove::<Fit>(fit_id(id));
        });
        return OptionsEnd::Open;
    }
    if ctx.data(|d| d.get_temp::<Before<S>>(key)).is_none() {
        ctx.data_mut(|d| d.insert_temp(key, Before { program: now, person: authorship_ui::person() }));
    }
    let (mut save, mut cancel) = (false, false);
    // The window is laid out unseen for a few frames and measured, then it opens at the size that shows all its content (it
    // does not grow under the eyes while its grids take their widths). A new id: a window of egui keeps the size it had.
    let mut fit = ctx.data(|d| d.get_temp::<Fit>(fit_id(id))).unwrap_or_default();
    let shown = fit.size.is_some();
    let window_id = format!("{id}{}", if shown { "" } else { "#measure" });
    let mut measured = None;
    let r = crate::window::popup_shown(ctx, &window_id, tr("Program options"), fit.size.unwrap_or(size), None, open, shown, |_| {}, |ui| {
        let top = ui.min_rect().top();
        let room = (ui.available_height() - FOOTER).max(80.0);
        let out = egui::ScrollArea::vertical().id_salt((id, "options_scroll")).max_height(room).auto_shrink([false, true]).show(ui, |ui| {
            add(ui);
            ui.add_space(4.0);
        });
        measured = Some((out.content_size, top));
        // The buttons at the bottom of the window, however long the options are.
        let rest = ui.available_height() - FOOTER;
        if rest > 0.0 {
            ui.add_space(rest);
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new(tr("Save")).color(egui::Color32::WHITE)).fill(crate::window::NEW_BLUE)).clicked() {
                    save = true;
                }
                if ui.button(tr("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
    });
    if !shown {
        if let (Some((_, rect)), Some((content, top))) = (r, measured) {
            fit.frames += 1;
            if fit.frames >= MEASURED_FRAMES {
                // Around the content: the margins (10 each side, 6 + 8), the title above it, the buttons and a line under it.
                let outside = egui::vec2(20.0 + 12.0, (top - rect.top()) + FOOTER + 8.0 + 12.0);
                fit.size = Some(fitting(content, outside, egui::vec2(size[0], size[1]), ctx.content_rect().size()));
            }
            ctx.data_mut(|d| d.insert_temp(fit_id(id), fit));
            ctx.request_repaint();
        }
        // Nothing can be clicked yet.
        return OptionsEnd::Open;
    }
    end(ctx, key, save, cancel, open)
}

/// After a frame of the window: Save or × keeps what was changed, Cancel puts it back.
fn end<S: Clone + Send + Sync + 'static>(ctx: &egui::Context, key: egui::Id, save: bool, cancel: bool, open: &mut bool) -> OptionsEnd<S> {
    if cancel {
        *open = false;
        let before = ctx.data_mut(|d| {
            let b = d.get_temp::<Before<S>>(key);
            d.remove::<Before<S>>(key);
            b
        });
        crate::gcode_text_ui::forget_options_draft(ctx);
        authorship_ui::forget_edit(ctx);
        return match before {
            Some(b) => {
                if b.person != authorship_ui::person() {
                    let _ = authorship_ui::set_person(&b.person);
                }
                OptionsEnd::Cancelled(b.program)
            }
            None => OptionsEnd::Saved,
        };
    }
    if save || !*open {
        *open = false;
        ctx.data_mut(|d| d.remove::<Before<S>>(key));
        crate::gcode_text_ui::keep_options_draft(ctx);
        authorship_ui::forget_edit(ctx);
        return OptionsEnd::Saved;
    }
    OptionsEnd::Open
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rectangle of the shown window `id` (not the one measured unseen).
    fn shown_rect(ctx: &egui::Context, id: &str) -> Option<egui::Rect> {
        let name = format!("(Some({id:?}))");
        ctx.memory(|m| m.layer_ids().find(|l| format!("{:?}", l.id).ends_with(&name)).and_then(|l| m.area_rect(l.id)))
    }

    fn frame(ctx: &egui::Context, open: &mut bool, now: (bool, u32)) -> OptionsEnd<(bool, u32)> {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))), ..Default::default() };
        let mut end = OptionsEnd::Open;
        let mut out = ctx.run_ui(input, |ui| {
            end = window(ui.ctx(), "options_test", [340.0, 360.0], open, now, |ui| {
                for i in 0..30 {
                    ui.label(format!("option {i}"));
                }
                crate::gcode_text_ui::options_section(ui);
            });
        });
        out.textures_delta.clear();
        end
    }

    #[test]
    fn the_options_scroll_above_the_buttons_and_cancel_gives_back_what_was_there_when_the_window_opened() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut open = true;
        // Measured unseen first, then shown.
        for _ in 0..=MEASURED_FRAMES {
            assert_eq!(frame(&ctx, &mut open, (true, 120)), OptionsEnd::Open);
        }
        let height = || shown_rect(&ctx, "options_test").map(|r| r.height()).expect("the window is shown");
        let first = height();
        // The options change while the window is open; the window keeps its size, its buttons under a list that scrolls.
        for i in 0..8 {
            assert_eq!(frame(&ctx, &mut open, (false, 60 + i)), OptionsEnd::Open);
        }
        assert!((height() - first).abs() < 1.0 && first <= 700.0 * 0.92 + 1.0, "the window keeps its size, within the screen: {first} → {}", height());
        // A typeface chosen in the window is not taken by the editor while the window is open.
        let chosen = crate::gcode_text_ui::EditorPrefs { face: "fira".into(), size: 21.0 };
        ctx.data_mut(|d| d.insert_temp(crate::gcode_text_ui::draft_id(), chosen.clone()));
        assert_eq!(frame(&ctx, &mut open, (false, 60)), OptionsEnd::Open);
        assert_ne!(crate::gcode_text_ui::editor_prefs(), chosen);
        assert_eq!(ctx.data(|d| d.get_temp::<crate::gcode_text_ui::EditorPrefs>(crate::gcode_text_ui::draft_id())), Some(chosen.clone()), "the sample shows it");
        // Cancel: the options of the program as they were when the window opened, the choice forgotten.
        assert_eq!(end::<(bool, u32)>(&ctx, before_id("options_test"), false, true, &mut open), OptionsEnd::Cancelled((true, 120)));
        assert!(!open);
        assert_ne!(crate::gcode_text_ui::editor_prefs(), chosen);
        assert_eq!(ctx.data(|d| d.get_temp::<crate::gcode_text_ui::EditorPrefs>(crate::gcode_text_ui::draft_id())), None);
        // Opened again: what is there now is what Cancel gives back; the × keeps.
        open = true;
        frame(&ctx, &mut open, (false, 60));
        open = false;
        assert_eq!(frame(&ctx, &mut open, (false, 60)), OptionsEnd::Open, "not shown");
        open = true;
        frame(&ctx, &mut open, (false, 60));
        assert_eq!(end::<(bool, u32)>(&ctx, before_id("options_test"), true, false, &mut open), OptionsEnd::Saved);
        open = true;
        frame(&ctx, &mut open, (true, 30));
        assert_eq!(end::<(bool, u32)>(&ctx, before_id("options_test"), false, true, &mut open), OptionsEnd::Cancelled((true, 30)), "saved before: forgotten");
    }

    #[test]
    fn the_window_opens_at_the_size_that_shows_all_its_content_and_keeps_it() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut open = true;
        let long = "A long option that is much wider than the size the window was given at first, and more";
        let mut rect = || {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 900.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let _ = window(ui.ctx(), "fit_test", [300.0, 200.0], &mut open, (), |ui| {
                    crate::widgets::options_grid(ui, "fit_grid", |ui| {
                        for i in 0..12 {
                            ui.label(format!("Option {i}"));
                            ui.checkbox(&mut true.clone(), long);
                            ui.end_row();
                        }
                    });
                });
            });
            out.textures_delta.clear();
            shown_rect(&ctx, "fit_test")
        };
        // Unseen while it is measured.
        for _ in 0..MEASURED_FRAMES {
            assert_eq!(rect(), None, "no window is shown yet");
        }
        let first = rect().expect("shown");
        assert!(first.width() > 300.0 && first.height() > 200.0, "bigger than given: {first:?}");
        for _ in 0..5 {
            let r = rect().unwrap();
            assert!((r.width() - first.width()).abs() < 1.0 && (r.height() - first.height()).abs() < 1.0, "it does not grow: {first:?} → {r:?}");
        }
        // All the content is in the window, with its title, margins and buttons.
        assert!(first.width() >= 736.0 && first.height() >= 335.0, "{first:?}");
    }

    #[test]
    fn the_fitting_size_is_the_content_with_its_surroundings_within_the_screen() {
        let screen = egui::vec2(1000.0, 800.0);
        assert_eq!(fitting(egui::vec2(500.0, 300.0), egui::vec2(32.0, 100.0), egui::vec2(460.0, 520.0), screen), [532.0, 520.0]);
        assert_eq!(fitting(egui::vec2(2000.0, 2000.0), egui::vec2(32.0, 100.0), egui::vec2(460.0, 520.0), screen), [920.0, 736.0]);
    }
}

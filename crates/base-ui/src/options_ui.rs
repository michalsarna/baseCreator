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

/// Program options. `now` is the program's own options as they are (kept from the first frame the window is open, to be given
/// back on Cancel); `add` draws the options.
pub fn window<S: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: &str, size: [f32; 2], open: &mut bool, now: S, add: impl FnOnce(&mut egui::Ui)) -> OptionsEnd<S> {
    let key = before_id(id);
    if !*open {
        // Closed by the program: the next opening starts from what is there then.
        ctx.data_mut(|d| d.remove::<Before<S>>(key));
        return OptionsEnd::Open;
    }
    if ctx.data(|d| d.get_temp::<Before<S>>(key)).is_none() {
        ctx.data_mut(|d| d.insert_temp(key, Before { program: now, person: authorship_ui::person() }));
    }
    let (mut save, mut cancel) = (false, false);
    crate::window::popup(ctx, id, tr("Program options"), size, open, |ui| {
        let room = (ui.available_height() - FOOTER).max(80.0);
        egui::ScrollArea::vertical().id_salt((id, "options_scroll")).max_height(room).auto_shrink([false, true]).show(ui, |ui| {
            add(ui);
            ui.add_space(4.0);
        });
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
        assert_eq!(frame(&ctx, &mut open, (true, 120)), OptionsEnd::Open);
        let height = || ctx.memory(|m| m.layer_ids().find(|l| l.order != egui::Order::Background).and_then(|l| m.area_rect(l.id))).map(|r| r.height()).expect("the window is shown");
        let first = height();
        // The options change while the window is open; the window keeps its size, its buttons under a list that scrolls.
        for i in 0..8 {
            assert_eq!(frame(&ctx, &mut open, (false, 60 + i)), OptionsEnd::Open);
        }
        assert!((height() - first).abs() < 1.0 && first < 400.0, "the window keeps its size: {first} → {}", height());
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
}

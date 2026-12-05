//! Looking for a newer release on GitHub: once when the program starts (can be switched off in the program options) and on
//! demand from Help > Check for updates…. The releases of BaseCreator are in the repository of baseCreator and have the numbers of its
//! tags. The check and its window are in base-ui; this says which program they are about.
use crate::{App, VERSION};
use base_ui::dialogs::UpdateConfig;
use base_ui::i18n::tr;
use eframe::egui;

pub static CONFIG: UpdateConfig = UpdateConfig { app_name: "BaseCreator", repo: "michalsarna/baseCreator", version: VERSION };

impl App {
    /// Settings → Program options…: what the program does by itself.
    pub(crate) fn program_options_window(&mut self, ctx: &egui::Context) {
        let mut open = self.show_program_options;
        // Cancel gives back the options as they were when the window opened.
        let now = (self.check_updates, self.autosave_opts, self.ed.grid_prefs.other_program_note);
        let end = base_ui::options_ui::window(ctx, "program_options", [460.0, 480.0], &mut open, now, |ui| {
            use base_ui::widgets::{options_grid, options_line};
            options_grid(ui, "program_options_updates", |ui| {
                ui.label(tr("Updates"));
                ui.checkbox(&mut self.check_updates, tr("Look for a newer version when the program starts"));
                ui.end_row();
            });
            options_line(ui);
            options_grid(ui, "program_options_autosave", |ui| base_ui::autosave_ui::options_rows(ui, &mut self.autosave_opts));
            options_line(ui);
            options_grid(ui, "program_options_other_program", |ui| base_ui::other_program::options_row(ui, &mut self.ed.grid_prefs.other_program_note));
            options_line(ui);
            options_grid(ui, "program_options_grid", |ui| {
                self.web.options_ui(ui, false);
                ui.end_row();
                self.web.mcp_options_ui(ui);
                ui.end_row();
            });
            base_ui::authorship_ui::options_section(ui);
        });
        if let base_ui::options_ui::OptionsEnd::Cancelled((check_updates, autosave_opts, other_program_note)) = end {
            self.check_updates = check_updates;
            self.autosave_opts = autosave_opts;
            self.ed.grid_prefs.other_program_note = other_program_note;
        }
        self.show_program_options = open;
    }
}

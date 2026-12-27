//! A project created in another of the programs: before it opens, a window says so and offers that program (when it is installed)
//! or its page (when it is not). The project can still be opened here. *Don't show again* switches the window off
//! (`GridPrefs::other_program_note`); the program options switch it on again ([`options_row`]).
//!
//! The program of a project is the creator of its authorship block ([`base_core::programs::other_creator`]). The window asks
//! before the project gets a tab: the program calls [`OtherProgram::hold`] with the project it read (unlocked, when it is
//! protected) and opens the path that [`window`] gives back. A project created in BaseCreator opens without the window: every
//! program opens its drawings, and BaseCreator keeps no settings of its own in them.
use crate::i18n::{lang, tr, trf};
use crate::theme;
use base_core::programs::{self, Program};
use egui::RichText;
use std::path::{Path, PathBuf};

/// The question of one project.
struct Ask {
    path: PathBuf,
    program: Program,
    /// Where the other program is installed.
    at: Option<PathBuf>,
    dont_show: bool,
    /// Why the other program could not be started.
    failed: Option<String>,
}

/// The window, and the projects that open here without it.
#[derive(Default)]
pub struct OtherProgram {
    ask: Option<Ask>,
    /// The projects the user chose to open here in this run of the program: they are not asked about again.
    here: Vec<PathBuf>,
}

impl OtherProgram {
    /// Before a project gets a tab: true when it waits for the answer of the window (the program does not open it now). `creator`
    /// is the program of the creator of its authorship block, `this` the name of this program, `on` the option of the window.
    pub fn hold(&mut self, path: &Path, creator: Option<&str>, this: &str, on: bool) -> bool {
        if !on || self.here.iter().any(|p| p == path) {
            return false;
        }
        let Some(program) = programs::other_creator(creator, this).filter(|p| p.name != "BaseCreator") else { return false };
        self.ask = Some(Ask { path: path.to_path_buf(), program, at: programs::installed(program), dont_show: false, failed: None });
        true
    }

    /// A project that opens without the window: the own unsaved work of the program that is recovered.
    pub fn pass(&mut self, path: &Path) {
        if !self.here.iter().any(|p| p == path) {
            self.here.push(path.to_path_buf());
        }
    }

    /// The window is open.
    pub fn is_open(&self) -> bool {
        self.ask.is_some()
    }
}

/// The text of *Don't show again*.
const DONT_SHOW_TIP: &str = "Projects of other programs then open here without this question. Program options bring the window back.";

/// The window of the project of another program, while there is one. Gives back the path of the project when it is to be opened
/// here. Any answer with *Don't show again* switches `on` off.
///
/// A bar in the colour of the scheme with the title on top; three buttons half as big again as usual side by side: *Open here* (green), *Download …*
/// or *Open in …* (blue) and *Cancel* (orange).
pub fn window(ctx: &egui::Context, st: &mut OtherProgram, on: &mut bool) -> Option<PathBuf> {
    let ask = st.ask.as_mut()?;
    let name = ask.program.name;
    let (mut here, mut close) = (false, false);
    let style = ctx.global_style();
    let frame = egui::Frame::window(&style).inner_margin(0);
    let r = frame.corner_radius;
    let program = match &ask.at {
        Some(_) => trf("Open in {}", &[&name]),
        None => trf("Download {}", &[&name]),
    };
    let labels = [tr("Open here").to_string(), program, tr("Cancel").to_string()];
    // Wider than usual when a language makes the buttons long: each of the three fits its text.
    let font = egui::FontId::proportional(style.text_styles.get(&egui::TextStyle::Button).map_or(14.0, |f| f.size) * 1.25);
    let widest = labels.iter().map(|l| ctx.fonts_mut(|f| f.layout_no_wrap(l.clone(), font.clone(), egui::Color32::WHITE).size().x)).fold(0.0, f32::max);
    let width = WIDTH.max(3.0 * (widest + 2.0 * style.spacing.button_padding.x + 8.0) + 2.0 * style.spacing.item_spacing.x);
    egui::Window::new(tr("Project of another program")).title_bar(false).frame(frame).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        // The bar of the title in the colour of the scheme, with the cross that closes the window as Cancel does.
        egui::Frame::new().fill(theme::accent()).corner_radius(egui::CornerRadius { nw: r.nw, ne: r.ne, sw: 0, se: 0 }).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Project of another program")).strong().size(16.0).color(theme::accent_ink()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // The cross is drawn (not every font has the sign).
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                    let c = rect.center();
                    let d = if resp.hovered() { 6.0 } else { 5.0 };
                    let ink = egui::Stroke::new(2.0, theme::accent_ink());
                    ui.painter().line_segment([c + egui::vec2(-d, -d), c + egui::vec2(d, d)], ink);
                    ui.painter().line_segment([c + egui::vec2(-d, d), c + egui::vec2(d, -d)], ink);
                    if resp.on_hover_text(tr("Cancel")).clicked() {
                        close = true;
                    }
                });
            });
        });
        egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 4, bottom: 10 }).show(ui, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(trf("This project was created in {}.", &[&name])).strong());
            ui.label(trf("It can be opened here too: its settings for {} stay in the file unchanged.", &[&name]));
            match &ask.at {
                Some(_) => ui.label(trf("{} is installed on this computer.", &[&name])),
                None => ui.label(trf("{} is not installed on this computer: the page of the programs has it.", &[&name])),
            };
            if let Some(e) = &ask.failed {
                ui.colored_label(ui.visuals().error_fg_color, trf("{} could not be started: {}", &[&name, e]));
            }
            ui.add_space(6.0);
            let [l0, l1, l2] = labels;
            let [h, p, c] = buttons(ui, font, [(l0, theme::go_fill()), (l1, theme::test_fill()), (l2, theme::cancel_fill())]);
            here |= h;
            close |= c;
            if p {
                match &ask.at {
                    Some(at) => match programs::open_with(at, &ask.path) {
                        Ok(()) => close = true,
                        Err(e) => ask.failed = Some(e),
                    },
                    // The page opens in the browser; the window stays, the project can still be opened here.
                    None => ctx.open_url(egui::OpenUrl::new_tab(programs::download_page(ask.program, lang().code() == "pl"))),
                }
            }
            ui.add_space(4.0);
            ui.separator();
            ui.checkbox(&mut ask.dont_show, tr("Don't show again")).on_hover_text(tr(DONT_SHOW_TIP));
        });
    });
    if here || close {
        return finish(st, on, here);
    }
    None
}

/// The width of the text of the window (more when the buttons need it).
const WIDTH: f32 = 480.0;

/// The buttons of the answers in one row, of equal width, half as high again as a button and with text a quarter bigger, each
/// in its colour with white text. Returns which was clicked.
fn buttons(ui: &mut egui::Ui, font: egui::FontId, b: [(String, egui::Color32); 3]) -> [bool; 3] {
    let gap = ui.spacing().item_spacing.x;
    let w = (ui.available_width() - 2.0 * gap) / 3.0;
    let h = ui.spacing().interact_size.y * 1.5;
    let mut out = [false; 3];
    ui.horizontal(|ui| {
        for (i, (text, fill)) in b.into_iter().enumerate() {
            let button = egui::Button::new(RichText::new(text).strong().font(font.clone()).color(egui::Color32::WHITE)).fill(fill);
            out[i] = ui.add_sized([w, h], button).clicked();
        }
    });
    out
}

/// The window was answered: it closes, *Don't show again* switches `on` off, and with `here` the project opens here (and is not
/// asked about again in this run).
fn finish(st: &mut OtherProgram, on: &mut bool, here: bool) -> Option<PathBuf> {
    let ask = st.ask.take()?;
    if ask.dont_show {
        *on = false;
    }
    if !here {
        return None;
    }
    st.here.push(ask.path.clone());
    Some(ask.path)
}

/// The row of *Program options* (a grid of two columns) that switches the window on or off.
pub fn options_row(ui: &mut egui::Ui, on: &mut bool) {
    ui.label(tr("Projects of other programs"));
    ui.checkbox(on, tr("Tell when a project was created in another program")).on_hover_text(tr("Off: a project created in another program opens here without a question."));
    ui.end_row();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_project_of_another_program_waits() {
        let mut st = OtherProgram::default();
        let p = Path::new("/x/sign.cre");
        assert!(!st.hold(p, Some("MillCreator"), "MillCreator", true));
        assert!(!st.hold(p, None, "MillCreator", true));
        assert!(!st.hold(p, Some("LightCreator"), "MillCreator", false), "the option is off");
        assert!(!st.is_open());
        assert!(!st.hold(p, Some("BaseCreator"), "MillCreator", true), "a project of BaseCreator opens without the window");
        assert!(!st.is_open());
        assert!(st.hold(p, Some("LightCreator"), "MillCreator", true));
        assert!(st.is_open());
        assert!(st.hold(p, Some("LightCreator"), "BaseCreator", true), "BaseCreator still asks about the projects of the others");
    }

    #[test]
    fn opening_here_is_not_asked_again_and_dont_show_switches_the_window_off() {
        let mut st = OtherProgram::default();
        let p = Path::new("/x/sign.cre");
        let mut on = true;
        // Cancel: nothing opens, the next opening asks again.
        assert!(st.hold(p, Some("PenCreator"), "LightCreator", true));
        assert_eq!(finish(&mut st, &mut on, false), None);
        assert!(!st.is_open() && on);
        assert!(st.hold(p, Some("PenCreator"), "LightCreator", on));
        // Open here with Don't show again: the path comes back and the option is off.
        st.ask.as_mut().unwrap().dont_show = true;
        assert_eq!(finish(&mut st, &mut on, true).as_deref(), Some(p));
        assert!(!on);
        // That project opens here without a question for the rest of the run, even with the option on.
        assert!(!st.hold(p, Some("PenCreator"), "LightCreator", true));
        assert!(st.hold(Path::new("/x/other.cre"), Some("PenCreator"), "LightCreator", true));
    }

    #[test]
    fn the_window_shows_and_program_options_have_the_switch() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut st = OtherProgram::default();
        assert!(st.hold(Path::new("/x/sign.cre"), Some("LightCreator"), "MillCreator", true));
        let mut on = true;
        for _ in 0..2 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert_eq!(window(ui.ctx(), &mut st, &mut on), None);
                egui::Grid::new("o").show(ui, |ui| options_row(ui, &mut on));
            });
            out.textures_delta.clear();
        }
        assert!(st.is_open() && on);
    }
}

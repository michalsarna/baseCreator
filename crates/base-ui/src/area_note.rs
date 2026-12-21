//! The note that objects lie beside the work area (or beside the work areas of the sides or faces of the job): a job is made only
//! of what lies at least partly on its work area, so these are not in the preview, in the G-code or on the machine; and that
//! objects reach beyond its edge (they are in the job, but the machine may not reach all of them). Told when the
//! person opens the preview, shows the G-code or starts the machine; it stays in the middle of the window, half as big again as
//! the text around it, until it is closed or the next one comes.
use crate::i18n::trf;
use egui::RichText;

/// What the note says: how many objects lie wholly beside the work area (`count`) and how many reach beyond its edge (`partly`),
/// and whether the job has more than one work area (the sides or faces).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outside {
    pub count: usize,
    pub partly: usize,
    pub several: bool,
}

/// What of these notes the person does not want to see again for the project that is open, until it is opened again: the note (of the
/// preview and the G-code) and the question before a job. Kept with the editor of each open project (`EditorState::outside_quiet`),
/// never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Quiet {
    pub note: bool,
    pub start: bool,
}

thread_local! {
    /// The note being shown (kept here, not in the memory of egui: the programs tell it where they have no `egui::Context`).
    /// Of the thread of the interface, which tells it and draws it.
    static NOTE: std::cell::Cell<Option<Outside>> = const { std::cell::Cell::new(None) };
    /// The note shown has the box to keep it away for the project (it was told by [`tell_job`]).
    static MUTABLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The question before a job: what lies beside the work area and the line the job starts at.
    static ASK: std::cell::Cell<Option<(Outside, usize)>> = const { std::cell::Cell::new(None) };
    /// The box of the question, ticked or not.
    static TICK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn id() -> egui::Id {
    egui::Id::unique("area_note_outside")
}

/// Tell the person that `count` objects lie beside the work area and `partly` reach beyond its edge (`several`: the work areas of
/// the sides or faces). Nothing is shown for none, and an older note goes.
pub fn tell(count: usize, partly: usize, several: bool) {
    NOTE.with(|n| n.set((count + partly > 0).then_some(Outside { count, partly, several })));
    MUTABLE.with(|m| m.set(false));
}

/// As [`tell`], for the preview and the G-code: with a box that keeps the note away for this project, and nothing when it was ticked.
pub fn tell_job(count: usize, partly: usize, several: bool, quiet: &Quiet) {
    if quiet.note {
        tell(0, 0, false);
        return;
    }
    tell(count, partly, several);
    MUTABLE.with(|m| m.set(true));
}

/// The note shown now, if one is.
pub fn shown() -> Option<Outside> {
    NOTE.with(|n| n.get())
}

/// Before a job that starts at line `from`: true when it may go on now (nothing lies beside the work area, or the person said not to be
/// asked again for this project). Otherwise the question opens, and [`show`] gives back `from` when *Continue* is pressed.
pub fn ask_start(count: usize, partly: usize, several: bool, from: usize, quiet: &Quiet) -> bool {
    if count + partly == 0 || quiet.start {
        return true;
    }
    // The question says what the note would.
    tell(0, 0, false);
    ASK.with(|a| a.set(Some((Outside { count, partly, several }, from))));
    TICK.with(|t| t.set(false));
    false
}

/// The question that is open: what lies beside the work area and the line the job would start at.
pub fn asked() -> Option<(Outside, usize)> {
    ASK.with(|a| a.get())
}

/// The question is answered: *Continue* (`go`) or *Cancel*, with the box *Do not show again in this session* ticked or not. The line
/// to start the job at when it goes on. The box counts only with *Continue*: from then on the jobs of this project start without asking.
pub fn answer(go: bool, tick: bool, quiet: &mut Quiet) -> Option<usize> {
    let (_, from) = ASK.with(|a| a.take())?;
    if go && tick {
        quiet.start = true;
    }
    go.then_some(from)
}

/// Another project is shown: what was told or asked about the one before goes.
pub fn forget() {
    tell(0, 0, false);
    ASK.with(|a| a.set(None));
}

/// The words of the note.
pub fn text(o: Outside) -> String {
    let mut out = vec![];
    if o.count > 0 {
        out.push(if o.several {
            trf("{} object(s) lie outside the work areas of their sides and are not in the job.", &[&o.count])
        } else {
            trf("{} object(s) lie outside the work area and are not in the job.", &[&o.count])
        });
    }
    if o.partly > 0 {
        out.push(if o.several {
            trf("{} object(s) reach beyond the edges of the work areas of their sides.", &[&o.partly])
        } else {
            trf("{} object(s) reach beyond the edge of the work area.", &[&o.partly])
        });
    }
    out.join(" ")
}

/// The words of the box that keeps a note or the question away for the project.
const QUIET: &str = "Do not show again in this session";

/// Draw the note and the question, every frame (nothing while there is none). `quiet` is that of the project shown. The line to start
/// the job at when *Continue* was pressed.
pub fn show(ctx: &egui::Context, quiet: &mut Quiet) -> Option<usize> {
    note(ctx, quiet);
    question(ctx, quiet)
}

fn note(ctx: &egui::Context, quiet: &mut Quiet) {
    let Some(o) = shown() else { return };
    let mutable = MUTABLE.with(|m| m.get());
    let mut close = false;
    // In the middle of the window and half as big again as the text around it, so that it is seen.
    const BIG: f32 = 1.5;
    egui::Area::new(id().with("area"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            let orange = egui::Color32::from_rgb(0xe8, 0x7a, 0x14);
            let size = egui::TextStyle::Body.resolve(ui.style()).size * BIG;
            let frame = egui::Frame::window(ui.style()).stroke(egui::Stroke::new(1.5 * BIG, orange)).inner_margin(egui::Margin::symmetric((12.0 * BIG) as i8, (8.0 * BIG) as i8));
            frame.show(ui, |ui| {
                ui.set_max_width(520.0 * BIG);
                ui.spacing_mut().item_spacing.x *= BIG;
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("⚠").color(orange).strong().size(size));
                    ui.add(egui::Label::new(RichText::new(text(o)).size(size)).wrap());
                    if ui.add(egui::Button::new(RichText::new("×").size(size))).on_hover_text(crate::i18n::tr("Close")).clicked() {
                        close = true;
                    }
                });
                if mutable {
                    ui.checkbox(&mut quiet.note, RichText::new(crate::i18n::tr(QUIET)).size(size / BIG * 1.2));
                }
            });
        });
    if close {
        tell(0, 0, false);
    }
}

/// The question before a job: what lies beside the work area, *Continue* in green, *Cancel* in blue, and the box that starts the next
/// jobs of the project without asking.
fn question(ctx: &egui::Context, quiet: &mut Quiet) -> Option<usize> {
    let (o, _) = asked()?;
    let mut tick = TICK.with(|t| t.get());
    let (mut go, mut cancel) = (false, false);
    crate::window::bar_window(ctx, "area_note_start", &crate::i18n::tr("Objects outside the work area"), |ui| {
        ui.add(egui::Label::new(text(o)).wrap());
        ui.add(egui::Label::new(crate::i18n::tr("Start the job anyway?")).wrap());
        ui.checkbox(&mut tick, crate::i18n::tr(QUIET)).on_hover_text(crate::i18n::tr("The next jobs of this project start without this question, until the project is opened again."));
        ui.add_space(4.0);
        ui.columns(2, |c| {
            go = c[0].add_sized([c[0].available_width(), 34.0], crate::window::wide_button(&crate::i18n::tr("Continue"), crate::window::SAVE_GREEN)).clicked();
            cancel = c[1].add_sized([c[1].available_width(), 34.0], crate::window::wide_button(&crate::i18n::tr("Cancel"), crate::window::BLUE)).clicked();
        });
    });
    TICK.with(|t| t.set(tick));
    if go || cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return answer(go, tick, quiet);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_is_told_shown_replaced_and_gone_with_none() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        tell(0, 0, false);
        assert_eq!(shown(), None);
        tell(3, 0, false);
        assert_eq!(shown(), Some(Outside { count: 3, partly: 0, several: false }));
        // (Words of any language: other tests may switch it.)
        let (off, part) = (text(Outside { count: 3, partly: 0, several: false }), text(Outside { count: 0, partly: 4, several: false }));
        assert!(off.contains('3') && part.contains('4') && off != part);
        assert_eq!(text(Outside { count: 3, partly: 4, several: false }), format!("{off} {part}"), "both, the ones left out first");
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            show(ui.ctx(), &mut Quiet::default());
        });
        out.textures_delta.clear();
        tell(5, 1, true);
        assert_eq!(shown(), Some(Outside { count: 5, partly: 1, several: true }), "the next one replaces it");
        tell(0, 2, false);
        assert_eq!(shown().map(|o| o.partly), Some(2), "only reaching beyond the edge");
        tell(0, 0, false);
        assert_eq!(shown(), None, "none: no note");
    }

    #[test]
    fn the_note_and_the_question_can_be_kept_away_for_the_project() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        let mut quiet = Quiet::default();
        tell_job(2, 0, false, &quiet);
        assert_eq!(shown().map(|o| o.count), Some(2));
        quiet.note = true;
        tell_job(2, 0, false, &quiet);
        assert_eq!(shown(), None, "not again once the box is ticked");
        // Nothing beside the work area: no question.
        assert!(ask_start(0, 0, false, 0, &quiet));
        assert!(asked().is_none());
        // The question: nothing goes on until it is answered; Cancel starts nothing, also with the box ticked.
        assert!(!ask_start(3, 1, false, 7, &quiet));
        assert_eq!(asked(), Some((Outside { count: 3, partly: 1, several: false }, 7)));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| assert_eq!(show(ui.ctx(), &mut quiet), None));
        out.textures_delta.clear();
        assert_eq!(answer(false, true, &mut quiet), None);
        assert!(asked().is_none() && !quiet.start, "Cancel: the box does not count");
        assert!(!ask_start(3, 0, false, 0, &quiet));
        assert_eq!(answer(true, false, &mut quiet), Some(0), "Continue");
        assert!(!quiet.start && !ask_start(3, 0, false, 5, &quiet), "asked again");
        assert_eq!(answer(true, true, &mut quiet), Some(5));
        assert!(quiet.start && ask_start(3, 0, false, 0, &quiet) && asked().is_none(), "ticked with Continue: not asked again");
        // Another project is shown: the question and the note go.
        assert!(!ask_start(1, 0, false, 0, &Quiet::default()));
        tell(4, 0, false);
        forget();
        assert!(asked().is_none() && shown().is_none());
    }
}

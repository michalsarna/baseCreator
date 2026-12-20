//! The work of a program while its window is not drawn. With the screen off, or the window minimised or covered, `eframe` does not
//! call `App::ui` at all, only `App::logic`. What must not wait for the screen (the machine, photos and recordings, the web page with
//! its STOP, the automatic saving) is done from there: [`Unseen::logic`] says when.
use std::time::Duration;

/// How often the work is done at least while the window is not drawn.
pub const EVERY: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Unseen {
    drawn: bool,
}

impl Unseen {
    /// The window is being drawn: its own frame does the work.
    pub fn drawn(&mut self) {
        self.drawn = true;
    }

    /// Call it in `App::logic`, which comes before every `App::ui` too. Is the window not drawn, so that the work is to be done here?
    /// The system does not always tell that a window is hidden; then it shows by the last call that no drawing followed.
    /// In such a pass nothing may be shown, and the keys, the pointer and the time of `ctx.input` are those of the last drawn frame.
    /// `busy`: there is something to do (a machine, a recording, the web page), so the next call has to come.
    pub fn logic(&mut self, ctx: &egui::Context, busy: bool) -> bool {
        let drawn = std::mem::take(&mut self.drawn);
        if busy {
            ctx.request_repaint_after(EVERY);
        }
        !drawn || ctx.input(|i| i.viewport().visible() == Some(false))
    }
}

/// The system or a person wants to close a window that is not drawn, and there is unsaved work: the program stays and the window comes
/// up with the question.
pub fn stay_and_ask(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
}

/// For the tests of the programs: `logic` as `eframe` calls it for a window that is not drawn.
#[cfg(any(test, feature = "tool-checks"))]
pub fn hidden_pass(ctx: &egui::Context, close: bool, logic: impl FnOnce(&egui::Context)) -> egui::LogicOutput {
    let mut input = egui::RawInput::default();
    let info = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    info.minimized = Some(false);
    info.occluded = Some(true);
    if close {
        info.events.push(egui::ViewportEvent::Close);
    }
    ctx.run_logic(&input, logic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_is_done_only_when_the_window_is_not_drawn() {
        let (ctx, mut u, mut done) = (egui::Context::default(), Unseen::default(), 0);
        let seen = |u: &mut Unseen, done: &mut i32| {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                *done += u.logic(ui.ctx(), true) as i32;
                u.drawn();
            });
            out.textures_delta.clear();
        };
        seen(&mut u, &mut done);
        done = 0;
        for _ in 0..3 {
            seen(&mut u, &mut done);
        }
        assert_eq!(done, 0, "a drawn window does it in its own frame");
        for _ in 0..3 {
            let _ = hidden_pass(&ctx, false, |c| done += u.logic(c, true) as i32);
        }
        assert_eq!(done, 3, "from the first pass when the system tells that it is hidden");
        // A system that says nothing: the second pass without a drawing tells it.
        u.drawn();
        for _ in 0..3 {
            let _ = ctx.run_logic(&egui::RawInput::default(), |c| done += u.logic(c, true) as i32);
        }
        assert_eq!(done, 5);
    }
}

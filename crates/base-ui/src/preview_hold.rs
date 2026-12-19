//! When the preview of a job is made: only when its tab is opened or gone to (or when the person asks for it), never while the project
//! is being changed, also with the preview in a pane beside the drawing. Until then it shows the project as it was: the program keeps
//! here what the preview was made from and draws from that.
use crate::i18n::tr;
use crate::theme;
use egui::RichText;

/// What the preview shows. `S` is what a program draws its preview from: the drawing, the layers, the machine, the moves.
pub struct PreviewHold<S> {
    kept: Option<Kept<S>>,
    due: bool,
    /// The last frame the preview was drawn in, and in which window.
    seen: Option<(egui::ViewportId, u64)>,
}

struct Kept<S> {
    slot: usize,
    stamp: u64,
    /// `None` while the program draws from it.
    state: Option<S>,
}

impl<S> Default for PreviewHold<S> {
    fn default() -> Self {
        PreviewHold { kept: None, due: false, seen: None }
    }
}

impl<S> PreviewHold<S> {
    /// Make the preview again the next time it is drawn: the person went to it (`Panes::take_gone_to`), pressed *Refresh* or its button,
    /// or started a test of the job.
    pub fn refresh(&mut self) {
        self.due = true;
    }

    /// Call it every time the preview is drawn. `true`: make the preview now and [`PreviewHold::keep`] what it was made from. That is
    /// when the preview was not on the screen in the frame before, when it was asked for, and when it was one of another project
    /// (`slot`).
    pub fn begin(&mut self, ctx: &egui::Context, slot: usize) -> bool {
        let (window, frame) = (ctx.viewport_id(), ctx.cumulative_frame_nr());
        let shown = self.seen.is_some_and(|(w, f)| w == window && f + 1 >= frame);
        self.seen = Some((window, frame));
        std::mem::take(&mut self.due) || !shown || self.kept.as_ref().is_none_or(|k| k.slot != slot)
    }

    /// The preview is made now, of the project `slot` as it is at `stamp`.
    pub fn keep(&mut self, slot: usize, stamp: u64, state: S) {
        self.kept = Some(Kept { slot, stamp, state: Some(state) });
    }

    /// Has the project changed since the preview was made?
    pub fn stale(&self, stamp: u64) -> bool {
        self.kept.as_ref().is_some_and(|k| k.stamp != stamp)
    }

    /// What the preview was made from.
    pub fn state(&self) -> Option<&S> {
        self.kept.as_ref().and_then(|k| k.state.as_ref())
    }

    /// Take it out to draw from it; give it back with [`PreviewHold::give_back`].
    pub fn take(&mut self) -> Option<S> {
        self.kept.as_mut().and_then(|k| k.state.take())
    }

    pub fn give_back(&mut self, state: S) {
        if let Some(k) = &mut self.kept {
            k.state = Some(state);
        }
    }

    /// The title line of the preview; with `stale` it says that the project has changed since, with a button that makes the preview
    /// again.
    pub fn title(&mut self, ui: &mut egui::Ui, stale: bool) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tr("Preview")).strong());
            if stale {
                ui.add_space(8.0);
                // The button first: a narrow pane shows it whole, and the text goes on below.
                if ui.small_button(tr("Refresh")).clicked() {
                    self.refresh();
                    ui.ctx().request_repaint();
                }
                ui.label(RichText::new(tr("The project has changed since this preview was made.")).color(theme::text_dim()));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_is_made_when_it_comes_to_the_screen_and_not_while_the_project_changes() {
        let ctx = egui::Context::default();
        let mut hold: PreviewHold<&str> = PreviewHold::default();
        // One frame; `slot`: the preview is drawn, of this project.
        let frame = |hold: &mut PreviewHold<&str>, slot: Option<usize>| {
            let mut make = false;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                if let Some(s) = slot {
                    make |= hold.begin(ui.ctx(), s);
                }
            });
            out.textures_delta.clear();
            make
        };
        assert!(frame(&mut hold, Some(0)), "opened");
        hold.keep(0, 1, "first");
        for _ in 0..3 {
            assert!(!frame(&mut hold, Some(0)), "it stays on the screen");
        }
        assert!(!hold.stale(1) && hold.stale(2));
        let s = hold.take().unwrap();
        assert!(hold.state().is_none());
        hold.give_back(s);
        assert_eq!(hold.state(), Some(&"first"), "still the one it was made from");
        hold.refresh();
        assert!(frame(&mut hold, Some(0)), "asked for");
        assert!(!frame(&mut hold, Some(0)), "once");
        frame(&mut hold, None);
        assert!(frame(&mut hold, Some(0)), "gone to from another tab");
        assert!(frame(&mut hold, Some(1)), "another project");
    }
}

//! When the preview of a job is made: only when its tab is opened or gone to (or when the person asks for it), never while the project
//! is being changed, also with the preview in a pane beside the drawing. Until then it shows the project as it was: the program keeps
//! here what the preview was made from and draws from that.
use crate::i18n::tr;
use crate::theme;
use crate::window::SAVE_GREEN;
use egui::{Align, Color32, Layout, RichText};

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

    /// The title line of the preview; with `stale` it says that the project has changed since, with a big green button that makes the
    /// preview again, at the right end: at the very top of the tab, over the navigation cube. The line is as high without the
    /// button, so the picture does not move when it comes and goes.
    pub fn title(&mut self, ui: &mut egui::Ui, stale: bool) {
        self.title_line(ui, stale);
    }

    /// The place of the button, when it is there.
    fn title_line(&mut self, ui: &mut egui::Ui, stale: bool) -> Option<egui::Rect> {
        let mut place = None;
        let line = egui::vec2(ui.available_width(), REFRESH_HEIGHT + 4.0);
        ui.allocate_ui_with_layout(line, Layout::right_to_left(Align::Center), |ui| {
            ui.set_min_height(line.y);
            ui.add_space(8.0);
            // The button first: a narrow pane shows it whole, and the text is cut short (whole in its tip).
            if stale {
                let text = RichText::new(tr("Refresh")).color(Color32::WHITE).strong().size(16.0);
                let r = ui.add(egui::Button::new(text).fill(SAVE_GREEN).min_size(egui::vec2(REFRESH_WIDTH, REFRESH_HEIGHT)));
                place = Some(r.rect);
                if r.clicked() {
                    self.refresh();
                    ui.ctx().request_repaint();
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(8.0);
                ui.label(RichText::new(tr("Preview")).strong());
                if stale {
                    let text = RichText::new(tr("The project has changed since this preview was made.")).color(theme::text_dim());
                    ui.add(egui::Label::new(text).truncate());
                }
            });
        });
        place
    }
}

/// The least size of the *Refresh* button, in points: about as wide as the navigation cube with its arrows.
const REFRESH_WIDTH: f32 = 120.0;
const REFRESH_HEIGHT: f32 = 32.0;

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

    /// Wide and narrow: the button is whole at the right end of the first line, a click asks for the preview, and what is under the
    /// line stays where it is when the button goes.
    #[test]
    fn the_refresh_button_is_big_at_the_right_end_of_the_top_line() {
        for width in [900.0, 260.0] {
            let ctx = egui::Context::default();
            let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 200.0));
            let mut hold: PreviewHold<()> = PreviewHold::default();
            // One frame: the place of the button and the top of what is under the line.
            let frame = |hold: &mut PreviewHold<()>, stale: bool, events: Vec<egui::Event>| {
                let mut seen = (None, 0.0);
                let input = egui::RawInput { screen_rect: Some(area), events, ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| seen = (hold.title_line(ui, stale), ui.cursor().top()));
                out.textures_delta.clear();
                seen
            };
            frame(&mut hold, true, vec![]);
            let (r, under) = frame(&mut hold, true, vec![]);
            let r = r.unwrap();
            assert!(r.width() >= REFRESH_WIDTH && r.height() >= REFRESH_HEIGHT, "{r:?}");
            assert!(r.right() <= area.right() && r.right() > area.right() - 24.0 && r.top() < 16.0, "{r:?} in {area:?}");
            assert!(under >= r.bottom());
            let press = |pressed| egui::Event::PointerButton { pos: r.center(), button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            frame(&mut hold, true, vec![egui::Event::PointerMoved(r.center())]);
            frame(&mut hold, true, vec![press(true)]);
            assert!(!hold.due);
            frame(&mut hold, true, vec![press(false)]);
            assert!(hold.due, "asked for");
            assert_eq!(frame(&mut hold, false, vec![]), (None, under), "the picture stays");
        }
    }
}

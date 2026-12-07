//! The Test button beside START in the Control tab of every program: the job goes to the controller in its check mode (`$C` of
//! GRBL), nothing moves, and the preview opens and goes on at the pace of the controller's answers: after each answered line it
//! shows the part of the job up to that line.
use crate::i18n::tr;
use crate::theme;
use egui::{Button, RichText, Ui};
use std::time::{Duration, Instant};

/// How often the preview is moved on while it follows (a mill's preview carves its material again at every step).
const STEP: Duration = Duration::from_millis(120);

/// A preview following a test run.
#[derive(Clone, Debug)]
pub struct TestFollow {
    shares: Vec<f32>,
    /// The progress last given to the preview: when it is not there any more the person moved the slider.
    shown: f32,
    last: Option<Instant>,
}

impl TestFollow {
    /// For the lines sent to the controller; `by_time` as the preview measures its progress (see [`base_core::line_share::shares`]).
    pub fn new(lines: &[String], by_time: bool, rapid: f64) -> TestFollow {
        TestFollow { shares: base_core::line_share::shares(lines, by_time, rapid), shown: 0.0, last: None }
    }

    /// Every frame while the test runs, with the number of lines the controller answered: moves the preview's `progress` on.
    /// False when the person took the preview over (moved the slider or pressed Play): it is left to them from then on.
    pub fn follow(&mut self, answered: usize, progress: &mut f32, playing: bool) -> bool {
        if playing || (*progress - self.shown).abs() > 1e-4 {
            return false;
        }
        if self.last.is_some_and(|t| t.elapsed() < STEP) {
            return true;
        }
        self.set(answered, progress);
        true
    }

    /// The test ended: the preview shows the part answered, unless the person took it over.
    pub fn finish(&mut self, answered: usize, progress: &mut f32) {
        if (*progress - self.shown).abs() <= 1e-4 {
            self.set(answered, progress);
        }
    }

    fn set(&mut self, answered: usize, progress: &mut f32) {
        let s = base_core::line_share::share_after(&self.shares, answered);
        *progress = s;
        self.shown = s;
        self.last = Some(Instant::now());
    }
}

/// START (wide, in the colour of the scheme) and TEST (blue) in one row; each with whether it can be pressed and its tip.
/// Returns which was clicked.
pub fn start_and_test(ui: &mut Ui, start: (bool, &str), test: (bool, &str)) -> (bool, bool) {
    let gap = ui.spacing().item_spacing.x;
    let w = ui.available_width();
    let test_w = (w * 0.34).max(70.0);
    let start_w = (w - test_w - gap).max(60.0);
    ui.horizontal(|ui| {
        let go = Button::new(RichText::new(tr("Start").to_uppercase()).color(egui::Color32::WHITE).strong()).fill(theme::accent());
        let s = ui.add_enabled_ui(start.0, |ui| ui.add_sized([start_w, 40.0], go)).inner.on_hover_text(start.1).on_disabled_hover_text(start.1).clicked();
        let t = Button::new(RichText::new(tr("Test run").to_uppercase()).color(theme::test_ink()).strong()).fill(theme::test_fill());
        let t = ui.add_enabled_ui(test.0, |ui| ui.add_sized([test_w, 40.0], t)).inner.on_hover_text(test.1).on_disabled_hover_text(test.1).clicked();
        (s, t)
    })
    .inner
}

/// The tip of Test: why it cannot be pressed, or what it does. `has_check`: the controller has a check mode (GRBL; not a plotter
/// that does not speak G-code, not LinuxCNC).
pub fn test_tip(connected: bool, running: bool, has_check: bool) -> &'static str {
    if !has_check {
        tr("This controller has no check mode.")
    } else if !connected {
        tr("Connect to the machine first (Device tab)")
    } else if running {
        tr("A job is running.")
    } else {
        tr("Send the job in the check mode of the controller: nothing moves, and the preview goes on as the controller answers the lines.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_follows_the_answers_until_the_person_takes_it_over() {
        let lines: Vec<String> = ["G1 X10 F600", "G1 X20", "G1 X30", "G1 X40"].iter().map(|s| s.to_string()).collect();
        let mut f = TestFollow::new(&lines, false, 3000.0);
        let mut p = 0.0;
        assert!(f.follow(1, &mut p, false));
        assert_eq!(p, 0.25);
        // Within the step the preview waits; the end of the run shows all that was answered.
        assert!(f.follow(2, &mut p, false));
        assert_eq!(p, 0.25);
        f.finish(4, &mut p);
        assert_eq!(p, 1.0);
        // The slider moved by hand, or Play: the preview is the person's again.
        p = 0.6;
        assert!(!f.follow(4, &mut p, false));
        let mut g = TestFollow::new(&lines, false, 3000.0);
        let mut q = 0.0;
        assert!(!g.follow(1, &mut q, true));
        // Taken over: the end of the run leaves it where they put it.
        p = 0.6;
        f.finish(4, &mut p);
        assert_eq!(p, 0.6);
    }

    #[test]
    fn the_tip_says_why_test_cannot_be_pressed() {
        assert_eq!(test_tip(true, false, false), tr("This controller has no check mode."));
        assert_eq!(test_tip(false, false, true), tr("Connect to the machine first (Device tab)"));
        assert_eq!(test_tip(true, true, true), tr("A job is running."));
    }
}

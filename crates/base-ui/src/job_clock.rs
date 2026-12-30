//! The clock of a running job: how long it has run and about how long it still takes, in the status bar of the programs.
use crate::i18n::trf;
use base_core::job_time::LineTimes;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
struct Run {
    started: Instant,
    last: Instant,
    times: LineTimes,
    /// Where the job is, in the seconds of `times`.
    at: f64,
    /// How long the machine has been at work, without the pauses (seconds).
    ran: f64,
}

/// What the machine does with the job right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobNow {
    /// There is no job (or only a check of the program, where nothing moves).
    None,
    /// It has answered this many lines of the job.
    Runs { answered: usize },
    /// The same, but it stands still: a pause, a change of the pen, an open door.
    Waits { answered: usize },
}

impl JobNow {
    /// `state`: the state word of the machine; `held`: the job waits for the person.
    pub fn of(active: bool, held: bool, state: &str, answered: usize) -> JobNow {
        if !active {
            JobNow::None
        } else if held || matches!(state.split(':').next().unwrap_or(""), "Hold" | "Door" | "Alarm") {
            JobNow::Waits { answered }
        } else {
            JobNow::Runs { answered }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct JobClock {
    run: Option<Run>,
}

impl JobClock {
    /// The lines of a job were handed to the machine.
    pub fn start(&mut self, times: LineTimes) {
        self.start_at(times, Instant::now());
    }

    fn start_at(&mut self, times: LineTimes, now: Instant) {
        self.run = Some(Run { started: now, last: now, times, at: 0.0, ran: 0.0 });
    }

    /// Every frame, after the machine was asked: goes on with the job, or forgets it when there is none any more.
    pub fn follow(&mut self, job: JobNow) {
        match job {
            JobNow::None => self.run = None,
            JobNow::Runs { answered } => self.tick(answered, true, Instant::now()),
            JobNow::Waits { answered } => self.tick(answered, false, Instant::now()),
        }
    }

    fn tick(&mut self, answered: usize, works: bool, now: Instant) {
        let Some(r) = &mut self.run else { return };
        let dt = now.duration_since(r.last).as_secs_f64();
        r.last = now;
        if works {
            r.at += dt / r.pace();
            r.ran += dt;
        }
        // The controller has answered lines it is still working on: the job is somewhere between.
        let (sure, end) = r.times.between(answered);
        r.at = r.at.clamp(sure, end);
    }

    /// The seconds since the job was started, with its pauses.
    pub fn elapsed(&self) -> Option<f64> {
        self.run.as_ref().map(|r| r.last.duration_since(r.started).as_secs_f64())
    }

    /// The seconds the job still takes, at the pace the machine has kept so far.
    pub fn left(&self) -> Option<f64> {
        self.run.as_ref().map(|r| (r.times.total() - r.at).max(0.0) * r.pace())
    }

    /// The estimated seconds of the whole job.
    pub fn total(&self) -> Option<f64> {
        self.run.as_ref().map(|r| r.times.total())
    }
}

impl Run {
    /// How much longer than estimated the machine takes (a slower override, an acceleration that is not known): 1 at the start, and
    /// what was seen counts more the longer the job runs.
    fn pace(&self) -> f64 {
        let trust = 10.0 + self.times.total() * 0.02;
        ((self.ran + trust) / (self.at + trust)).clamp(0.2, 10.0)
    }
}

/// The progress of the running job (`done` of `total` lines) for a status bar that is filled from the right: the bar with the
/// percentage and, for a job (not for a check of the program), the times.
pub fn show(ui: &mut egui::Ui, (done, total): (usize, usize), clock: &JobClock) {
    if total == 0 || done >= total {
        return;
    }
    ui.add(egui::ProgressBar::new(done as f32 / total as f32).desired_width(120.0).desired_height(16.0).show_percentage());
    if let (Some(elapsed), Some(left), Some(all)) = (clock.elapsed(), clock.left(), clock.total()) {
        let t = |s: f64| crate::widgets::fmt_time(s);
        ui.label(trf("Elapsed {}, left {}", &[&t(elapsed), &t(left)])).on_hover_text(trf("The whole job: about {}. The time left follows the pace of the machine and stands still during a pause.", &[&t(all)]));
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base_core::{gcode_out::DwellWord, job_time::Pace, motion::Motion};

    /// 100 moves of one second each.
    fn job() -> LineTimes {
        let lines: Vec<String> = (1..=100).map(|i| format!("G1 X{} F600", i * 10)).collect();
        LineTimes::of(&lines, &Pace { rapid: 6000.0, motion: Motion::default(), dwell: DwellWord::PSeconds })
    }

    /// Run the clock with a machine that needs `slow` seconds for each move and has the next 16 in its queue.
    fn run(c: &mut JobClock, t0: Instant, from: usize, to: usize, slow: f64) -> Instant {
        let mut now = t0;
        for i in from..to {
            now = t0 + Duration::from_secs_f64((i - from + 1) as f64 * slow);
            c.tick((i + 17).min(100), true, now);
        }
        now
    }

    #[test]
    fn the_time_left_runs_down_and_stands_still_in_a_pause() {
        let mut c = JobClock::default();
        assert_eq!((c.elapsed(), c.left()), (None, None));
        let t0 = Instant::now();
        c.start_at(job(), t0);
        assert_eq!((c.total(), c.left()), (Some(100.0), Some(100.0)));
        let now = run(&mut c, t0, 0, 40, 1.0);
        assert!((c.left().unwrap() - 60.0).abs() < 1.0, "{:?}", c.left());
        assert_eq!(c.elapsed(), Some(40.0));
        let before = c.left();
        for i in 1..=100 {
            c.tick(56, false, now + Duration::from_secs(i));
        }
        assert_eq!(c.left(), before, "a pause does not count down");
        assert_eq!(c.elapsed(), Some(140.0), "but the clock goes on");
    }

    #[test]
    fn a_pause_is_known_by_the_state_or_the_question() {
        assert_eq!(JobNow::of(true, false, "Run", 3), JobNow::Runs { answered: 3 });
        assert_eq!(JobNow::of(true, false, "Hold:0", 3), JobNow::Waits { answered: 3 });
        assert_eq!(JobNow::of(true, true, "Idle", 3), JobNow::Waits { answered: 3 });
        let mut c = JobClock::default();
        c.start(job());
        c.follow(JobNow::of(false, false, "Run", 3));
        assert_eq!(c.left(), None, "the job is over");
    }

    #[test]
    fn a_machine_slower_than_the_estimate_is_seen_and_the_end_is_the_end() {
        let mut c = JobClock::default();
        let t0 = Instant::now();
        c.start_at(job(), t0);
        run(&mut c, t0, 0, 60, 2.0);
        let left = c.left().unwrap();
        assert!((65.0..=82.0).contains(&left), "40 moves of 2 s are left: {left}");
        let mut c = JobClock::default();
        c.start_at(job(), t0);
        run(&mut c, t0, 0, 100, 2.0);
        assert!(c.left().unwrap() < 1.0, "{:?}", c.left());
    }
}

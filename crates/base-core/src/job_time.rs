//! The time of every line of a job, from the G-code that is sent: the moves at their feeds with the speeding up and the slowing down of
//! the machine (see `motion`), and the waits (`G4`). With it a program tells how long a running job still takes.
use crate::gcode_out::DwellWord;
use crate::line_share::arc_len;
use crate::motion::{durations, Block, Motion, LOOKAHEAD};

/// What the lines take on a machine.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    /// The speed of the moves with `G0` (mm/min).
    pub rapid: f64,
    pub motion: Motion,
    /// How the program writes a wait.
    pub dwell: DwellWord,
}

/// The seconds from the start of a job to the end of every line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineTimes {
    /// When line `i` ends.
    ends: Vec<f64>,
    /// Up to when the job is surely done once line `i` was answered: a controller answers a move when it is planned, and moves of
    /// before may still be running. A wait or a stop is answered when everything before it is done.
    sure: Vec<f64>,
    /// How far the job can be then: the moves wait in the queue of the controller, which is full while a job is sent, so the machine is
    /// at the first of them. Before a wait, a stop and the end the queue runs empty: then it can be as far as the line itself.
    most: Vec<f64>,
}

impl LineTimes {
    pub fn of(lines: &[String], pace: &Pace) -> LineTimes {
        let rapid = if pace.rapid > 0.0 { pace.rapid } else { 3000.0 };
        let (mut pos, mut abs, mut inch, mut motion, mut feed) = ([0.0f64; 3], true, false, 0u8, 1000.0f64);
        let mut stop = true;
        let mut blocks: Vec<Block> = vec![];
        // For every line: how many moves there are up to its end, the seconds it takes besides them, and whether everything before it is
        // done when it is answered.
        let mut per_line: Vec<(usize, f64, bool)> = Vec::with_capacity(lines.len());
        for line in lines {
            let ws = crate::gcode_view::words(line);
            let unit = if inch { 25.4 } else { 1.0 };
            let (mut target, mut moved, mut extra, mut settles) = (pos, false, 0.0, false);
            let (mut ij, mut r) = ([None::<f64>; 2], None::<f64>);
            // `G4 X1.5` is a wait, not a move; the axis words of the lines below set or ask for a place and move nothing we know of.
            let wait = ws.iter().any(|&(c, v)| c == 'G' && v == 4.0);
            let no_move = wait || ws.iter().any(|&(c, v)| c == 'G' && matches!(v.round() as i32, 10 | 28 | 30 | 92));
            for &(c, v) in &ws {
                match c {
                    'G' => match v.round() as i32 {
                        g @ 0..=3 => motion = g as u8,
                        20 => inch = true,
                        21 => inch = false,
                        90 if v == 90.0 => abs = true,
                        91 if v == 91.0 => abs = false,
                        _ => {}
                    },
                    // The spindle (or a servo on its output) changes with the machine standing.
                    'M' => {
                        stop = true;
                        settles |= matches!(v as i32, 0 | 1 | 2 | 30);
                    }
                    'P' if wait => {
                        extra = match pace.dwell {
                            DwellWord::PMilliseconds => v / 1000.0,
                            _ => v,
                        }
                    }
                    'X' if wait => extra = v,
                    'F' => feed = v * unit,
                    'X' | 'Y' | 'Z' if !no_move => {
                        let ax = (c as u8 - b'X') as usize;
                        target[ax] = if abs { v * unit } else { pos[ax] + v * unit };
                        moved = true;
                    }
                    'I' => ij[0] = Some(v * unit),
                    'J' => ij[1] = Some(v * unit),
                    'R' => r = Some(v * unit),
                    _ => {}
                }
            }
            if wait {
                stop = true;
                settles = true;
            }
            if moved {
                let speed = if motion == 0 { rapid } else { feed.max(1.0) };
                if motion >= 2 {
                    // An arc is planned as its chord, and the way it is longer by is added at its feed.
                    let chord = (0..3).map(|i| (target[i] - pos[i]).powi(2)).sum::<f64>().sqrt();
                    extra += (arc_len(pos, target, ij, r, motion == 3) - chord).max(0.0) / speed * 60.0;
                }
                blocks.push(Block { to: target, feed: speed, stop });
                stop = false;
                pos = target;
            }
            per_line.push((blocks.len(), if extra.is_finite() { extra.max(0.0) } else { 0.0 }, settles));
        }
        let moves = durations([0.0; 3], &blocks, &pace.motion);
        let mut ends = Vec::with_capacity(lines.len());
        let mut sure = Vec::with_capacity(lines.len());
        let mut most = Vec::with_capacity(lines.len());
        // When every move ends, for the moves that may still be waiting in the controller.
        let mut move_ends: Vec<f64> = Vec::with_capacity(moves.len());
        let (mut t, mut done) = (0.0, 0.0f64);
        for (i, &(upto, extra, settles)) in per_line.iter().enumerate() {
            let empties = per_line.get(i + 1).is_none_or(|n| n.2);
            for m in &moves[move_ends.len()..upto] {
                t += m;
                move_ends.push(t);
            }
            t += extra;
            if let Some(e) = move_ends.last_mut().filter(|_| extra > 0.0 && !settles) {
                *e = t;
            }
            if settles {
                done = t;
            } else if let Some(i) = move_ends.len().checked_sub(LOOKAHEAD + 2) {
                done = done.max(move_ends[i]);
            }
            ends.push(t);
            sure.push(done);
            let running = move_ends.len().checked_sub(LOOKAHEAD + 1).filter(|_| !empties).map(|i| move_ends[i]);
            most.push(running.filter(|e| *e > done).unwrap_or(t).max(done));
        }
        LineTimes { ends, sure, most }
    }

    /// The seconds of the whole job.
    pub fn total(&self) -> f64 {
        self.ends.last().copied().unwrap_or(0.0)
    }

    /// Between which two moments of the job the machine is when it has answered this many lines.
    pub fn between(&self, answered: usize) -> (f64, f64) {
        match answered.min(self.ends.len()).checked_sub(1) {
            Some(i) => (self.sure[i], self.most[i]),
            None => (0.0, 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pace(dwell: DwellWord) -> Pace {
        Pace { rapid: 6000.0, motion: Motion::default(), dwell }
    }

    fn of(text: &str, dwell: DwellWord) -> LineTimes {
        LineTimes::of(&text.lines().map(String::from).collect::<Vec<_>>(), &pace(dwell))
    }

    #[test]
    fn moves_and_waits_count_and_comments_do_not() {
        // 100 mm at 6000 mm/min, 0.5 s, 50 mm at 3000 mm/min.
        let t = of("(Layer: X9)\nG21 G90\nG0 X100\nG4 P0.5\nG1 X150 F3000\n", DwellWord::PSeconds);
        assert_eq!(t.ends, [0.0, 0.0, 1.0, 1.5, 2.5]);
        assert_eq!((t.between(0), t.between(4), t.between(5)), ((0.0, 0.0), (1.5, 1.5), (1.5, 2.5)));
        assert_eq!(t.total(), 2.5);
        assert_eq!(of("G4 P500\n", DwellWord::PMilliseconds).total(), 0.5);
        let x = of("G4 X2\nG1 X60 F3600\n", DwellWord::XSeconds);
        assert_eq!(x.total(), 3.0, "the X of a wait is no move");
        assert_eq!(of("G20\nG1 X1 F60\n", DwellWord::PSeconds).total(), 1.0, "inches");
        assert_eq!(of("G92 X50\nG10 L20 P1 X9\n", DwellWord::PSeconds).total(), 0.0);
        assert_eq!(LineTimes::of(&[], &pace(DwellWord::PSeconds)).total(), 0.0);
    }

    #[test]
    fn an_arc_takes_the_time_of_its_length() {
        let t = of("G1 X0 Y0 F600\nG2 X20 Y0 I10 J0\n", DwellWord::PSeconds).total();
        assert!((t - std::f64::consts::PI).abs() < 1e-6, "{t}");
        let round = of("G1 X0 Y0 F600\nG3 X0 Y0 I10 J0\n", DwellWord::PSeconds).total();
        assert!((round - 2.0 * std::f64::consts::PI).abs() < 1e-6, "a whole circle: {round}");
    }

    #[test]
    fn answered_moves_may_still_be_running_but_not_after_a_wait() {
        let mut text = String::new();
        for i in 1..=40 {
            text += &format!("G1 X{} F600\n", i * 10);
        }
        text += "G4 P0\n";
        let t = of(&text, DwellWord::PSeconds);
        let (sure, end) = t.between(30);
        assert_eq!((sure, end), (14.0, 15.0), "sixteen moves wait or run");
        assert_eq!(t.between(5), (0.0, 5.0), "the queue is not full yet");
        assert_eq!(t.between(40), (24.0, 40.0), "nothing more comes before the wait");
        assert_eq!(t.between(41), (40.0, 40.0));
        assert_eq!(t.between(999), (40.0, 40.0));
    }

    #[test]
    fn a_machine_that_speeds_up_slowly_needs_longer() {
        let lines: Vec<String> = (1..=20).map(|i| format!("G1 X{} Y{} F6000", i * 5, (i % 2) * 5)).collect();
        let fast = LineTimes::of(&lines, &pace(DwellWord::PSeconds)).total();
        let slow = LineTimes::of(&lines, &Pace { motion: Motion::flat(200.0), ..pace(DwellWord::PSeconds) }).total();
        assert!(slow > fast * 1.5, "{slow} vs {fast}");
    }
}

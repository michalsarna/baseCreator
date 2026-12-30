//! How much of a job is done when the controller has answered its first lines: the share of the path (or of the time) up to the
//! end of each line. A preview follows a check run (`$C`) with it at the pace of the controller's answers.
//!
//! Only what moves counts: G0/G1/G2/G3 with X/Y/Z (arcs with I/J or R in the XY plane by their length along the arc, others as
//! straight lines), G90/G91, G20/G21 and F. Its own small module: in `gcode_view` it would change the layout of the viewer's code.

/// The share (0 to 1) of the job done after each line: `shares(..)[i]` once line `i` was answered. `by_time`: by the time of the
/// moves (cuts at their feed, rapids at `rapid` mm/min), as a preview that runs by the time; otherwise by the length of the path.
/// A job without moves goes on by the number of lines.
pub fn shares(lines: &[String], by_time: bool, rapid: f64) -> Vec<f32> {
    let rapid = if rapid > 0.0 { rapid } else { 3000.0 };
    let (mut pos, mut abs, mut inch, mut motion, mut feed) = ([0.0f64; 3], true, false, 0u8, 1000.0f64);
    let mut done = Vec::with_capacity(lines.len());
    let mut total = 0.0;
    for line in lines {
        let ws = crate::gcode_view::words(line);
        let unit = if inch { 25.4 } else { 1.0 };
        let mut target = pos;
        let (mut moved, mut ij, mut r) = (false, [None::<f64>; 2], None::<f64>);
        for &(c, v) in &ws {
            match c {
                'G' => match v.round() as i32 {
                    g @ 0..=3 => motion = g as u8,
                    20 => inch = true,
                    21 => inch = false,
                    90 => abs = true,
                    91 => abs = false,
                    _ => {}
                },
                'F' => feed = v * unit,
                'X' | 'Y' | 'Z' => {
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
        if moved {
            let len = if motion >= 2 { arc_len(pos, target, ij, r, motion == 3) } else { dist(pos, target) };
            let speed = if motion == 0 { rapid } else { feed.max(1.0) };
            total += if by_time { len / speed } else { len };
            pos = target;
        }
        done.push(total);
    }
    if total <= 0.0 {
        let n = lines.len().max(1) as f32;
        return (1..=lines.len()).map(|i| i as f32 / n).collect();
    }
    done.into_iter().map(|d| (d / total) as f32).collect()
}

/// The share after `answered` lines (0 before the first one).
pub fn share_after(shares: &[f32], answered: usize) -> f32 {
    if answered == 0 { 0.0 } else { shares.get(answered - 1).or(shares.last()).copied().unwrap_or(1.0) }
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
}

/// The length of an arc in the XY plane (with its climb along Z); a straight line when its centre cannot be found.
pub(crate) fn arc_len(a: [f64; 3], b: [f64; 3], ij: [Option<f64>; 2], r: Option<f64>, ccw: bool) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let chord = (dx * dx + dy * dy).sqrt();
    let (rad, sweep) = match (ij, r) {
        ([Some(_), _] | [_, Some(_)], _) => {
            let (cx, cy) = (a[0] + ij[0].unwrap_or(0.0), a[1] + ij[1].unwrap_or(0.0));
            let rad = (a[0] - cx).hypot(a[1] - cy);
            let (a0, a1) = ((a[1] - cy).atan2(a[0] - cx), (b[1] - cy).atan2(b[0] - cx));
            let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
            while sweep < 0.0 {
                sweep += std::f64::consts::TAU;
            }
            // The same point twice is a whole circle.
            if sweep < 1e-9 && chord < 1e-9 {
                sweep = std::f64::consts::TAU;
            }
            (rad, sweep)
        }
        (_, Some(rad)) if rad.abs() >= chord / 2.0 && chord > 1e-9 => {
            let half = (chord / 2.0 / rad.abs()).clamp(-1.0, 1.0).asin();
            // A negative R is the longer of the two arcs.
            (rad.abs(), if rad < 0.0 { std::f64::consts::TAU - 2.0 * half } else { 2.0 * half })
        }
        _ => return dist(a, b),
    };
    (rad * sweep).hypot(b[2] - a[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(t: &str) -> Vec<String> {
        t.lines().map(String::from).collect()
    }

    #[test]
    fn two_equal_moves_are_half_and_the_whole_job() {
        let s = shares(&lines("G21 G90\nG1 X10 F600\nG1 X20\n"), false, 3000.0);
        assert_eq!(s, vec![0.0, 0.5, 1.0]);
        assert_eq!(share_after(&s, 0), 0.0);
        assert_eq!(share_after(&s, 2), 0.5);
        assert_eq!(share_after(&s, 3), 1.0);
        assert_eq!(share_after(&s, 9), 1.0);
    }

    #[test]
    fn by_time_a_rapid_takes_less_than_a_cut_of_the_same_length() {
        // 10 mm at 3000 mm/min and 10 mm at 600 mm/min: the cut takes five times as long.
        let s = shares(&lines("G0 X10\nG1 X20 F600\n"), true, 3000.0);
        assert!((s[0] - 1.0 / 6.0).abs() < 1e-6, "{s:?}");
        assert_eq!(s[1], 1.0);
    }

    #[test]
    fn arcs_count_their_length_and_relative_and_inch_moves_are_read() {
        // A half circle of radius 10 (31.4 mm) then 31.4 mm straight on.
        let s = shares(&lines("G1 X0 Y0 F600\nG2 X20 Y0 I10 J0\nG91\nG1 X31.4159265\n"), false, 0.0);
        assert!((s[1] - 0.5).abs() < 1e-4, "{s:?}");
        let r = shares(&lines("G3 X20 Y0 R10\nG1 X51.4159265\n"), false, 0.0);
        assert!((r[0] - 0.5).abs() < 1e-4, "{r:?}");
        let inch = shares(&lines("G20\nG1 X1\nG21\nG1 X50.8\n"), false, 0.0);
        assert!((inch[1] - 0.5).abs() < 1e-6, "{inch:?}");
    }

    #[test]
    fn a_job_without_moves_goes_by_its_lines() {
        assert_eq!(shares(&lines("M3 S100\nM5\n"), false, 3000.0), vec![0.5, 1.0]);
        assert!(shares(&[], false, 3000.0).is_empty());
    }
}

//! The lines of a job that the machine answered with an error, kept so that the G-code editor can mark them after the job (or after a
//! check run, `$C`). The lines sent are not the text of the editor as it is: the comments are left out, long moves are split, a job
//! started in the middle has lines of its own before it and the speed of the spindle can be scaled. [`text_lines`] finds the line of
//! the text every line sent came from.

/// A job sent to the machine and the errors it got so far.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JobErrors {
    /// A new number for every job: what was worked out for one job is not used for the next.
    pub id: u64,
    /// The lines of the job as they were sent.
    pub lines: Vec<String>,
    /// The errors: the line sent (from 0) and the code of the error.
    pub errors: Vec<(usize, u32)>,
    /// A check run (`$C`): nothing moved.
    pub check: bool,
}

impl JobErrors {
    /// A new job: its lines, no errors yet.
    pub fn start(&mut self, lines: &[String], check: bool) {
        self.id += 1;
        self.lines = lines.to_vec();
        self.errors.clear();
        self.check = check;
    }

    /// The machine answered the line `line` (from 0) with the error `code`.
    pub fn error(&mut self, line: usize, code: u32) {
        if line < self.lines.len() && !self.errors.iter().any(|e| e.0 == line) {
            self.errors.push((line, code));
        }
    }
}

/// A line as the machine reads it: without comments (`;` to the end, `( )`), spaces and case.
fn bare(line: &str) -> String {
    let code = line.split(';').next().unwrap_or("");
    let mut out = String::with_capacity(code.len());
    let mut depth = 0;
    for c in code.chars() {
        match c {
            '(' => depth += 1,
            ')' if depth > 0 => depth -= 1,
            _ if depth > 0 || c.is_whitespace() => {}
            _ => out.push(c.to_ascii_uppercase()),
        }
    }
    out
}

/// The command of a bare line: its first letter and number (`G1`, `M3`).
fn command(bare: &str) -> &str {
    let end = bare.char_indices().skip(1).find(|(_, c)| c.is_ascii_alphabetic()).map_or(bare.len(), |(i, _)| i);
    &bare[..end]
}

/// How far ahead in the text a line sent is looked for.
const LOOK: usize = 64;

/// For every line of `sent`, the line of `text` (from 0) it came from, or `None`. The lines are matched in order; a line sent that is
/// not in the text (a piece of a long move, a line before a job started in the middle) belongs to the next line that is, and a line
/// whose words differ (a scaled spindle speed) to the line of the text with the same command where it was expected. When less than
/// half of the lines sent are found, the text is another program and nothing is matched.
pub fn text_lines(text: &str, sent: &[String]) -> Vec<Option<usize>> {
    let t: Vec<(usize, String)> = text.lines().enumerate().map(|(i, l)| (i, bare(l))).filter(|(_, l)| !l.is_empty()).collect();
    let s: Vec<String> = sent.iter().map(|l| bare(l)).collect();
    let mut out = vec![None; sent.len()];
    let (mut p, mut pending, mut found, mut sized) = (0usize, vec![], 0usize, 0usize);
    let mut started = false;
    for j in 0..s.len() {
        if s[j].is_empty() {
            continue;
        }
        sized += 1;
        // The first line is looked for in the whole text (a job started in the middle), but not for long.
        let reach = if started { (p + LOOK).min(t.len()) } else if sized <= 50 { t.len() } else { 0 };
        if let Some(k) = (p..reach).find(|&k| t[k].1 == s[j]) {
            for q in pending.drain(..) {
                out[q] = Some(t[k].0);
            }
            out[j] = Some(t[k].0);
            (p, found, started) = (k + 1, found + 1, true);
            continue;
        }
        let next_is_here = s[j + 1..].iter().find(|l| !l.is_empty()).is_some_and(|n| p < t.len() && *n == t[p].1);
        if started && !next_is_here && p < t.len() && command(&t[p].1) == command(&s[j]) {
            for q in pending.drain(..) {
                out[q] = Some(t[p].0);
            }
            out[j] = Some(t[p].0);
            p += 1;
            continue;
        }
        pending.push(j);
    }
    if found * 2 < sized {
        return vec![None; sent.len()];
    }
    out
}

/// The lines of `text` (from 0) the machine answered with an error, each with the code, in the order of the text.
pub fn marked(text: &str, job: &JobErrors) -> Vec<(usize, u32)> {
    if job.errors.is_empty() {
        return vec![];
    }
    marked_with(&text_lines(text, &job.lines), job)
}

/// [`marked`] with the lines of the text already found (`text_lines`).
pub fn marked_with(map: &[Option<usize>], job: &JobErrors) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = job.errors.iter().filter_map(|&(j, code)| map.get(j).copied().flatten().map(|l| (l, code))).collect();
    out.sort_unstable();
    out.dedup_by_key(|e| e.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_lines_sent_are_found_in_the_text_without_their_comments() {
        let text = "; LightCreator\nG21 ; mm\n\n; Layer: Cut\nG0 X0 Y0\nG1 X10 F600\nM30\n";
        let sent = lines(&["G21", "(Layer: Cut)", "G0 X0 Y0", "G1 X10 F600", "M30"]);
        assert_eq!(text_lines(text, &sent), vec![Some(1), None, Some(4), Some(5), Some(6)]);
    }

    #[test]
    fn a_split_move_a_scaled_spindle_and_a_job_started_in_the_middle_keep_to_their_lines() {
        let text = "G21\nM3 S16000\nG0 X0 Y0\nG1 X100 F600\nG1 Y10\nG1 X0\nM5\nM30\n";
        // The long move in two pieces, the speed spread over the range of the controller.
        let sent = lines(&["G21", "M3 S800", "G0 X0 Y0", "G1 X50 F600", "G1 X100 F600", "G1 Y10", "G1 X0", "M5", "M30"]);
        assert_eq!(text_lines(text, &sent), vec![Some(0), Some(1), Some(2), Some(3), Some(3), Some(4), Some(5), Some(6), Some(7)]);
        // Started at the fifth line: the lines that bring the machine there belong to it.
        let resumed = lines(&["G21", "G0 Z5", "G0 X100 Y0", "G1 Y10", "G1 X0", "M5", "M30"]);
        assert_eq!(text_lines(text, &resumed), vec![Some(0), Some(4), Some(4), Some(4), Some(5), Some(6), Some(7)]);
    }

    #[test]
    fn another_program_is_not_marked() {
        let text = "G21\nG0 X1\nG0 X2\nM30\n";
        let sent = lines(&["G20", "G1 X7", "G1 X8", "G1 X9"]);
        assert!(text_lines(text, &sent).iter().all(Option::is_none));
    }

    #[test]
    fn the_errors_of_a_job_are_its_lines_in_the_text() {
        let mut job = JobErrors::default();
        job.start(&lines(&["G21", "G99", "G1 X5", "G1 X100"]), true);
        job.error(3, 33);
        job.error(1, 20);
        job.error(1, 20);
        let text = "; start\nG21\nG99 ; what is this\n\nG1 X5\nG1 X100\nM30\n";
        assert_eq!(marked(text, &job), vec![(2, 20), (5, 33)]);
        let first = job.id;
        job.start(&lines(&["G21"]), false);
        assert!(job.id > first && job.errors.is_empty() && !job.check);
    }
}

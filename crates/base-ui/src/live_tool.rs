//! The mark of the pen or the bit on the work area, at the place the machine reports.
use egui::{Color32, Painter, Pos2, Stroke};

/// What the tool does where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolAt {
    /// On the paper, or in the material.
    Down,
    /// Above it: moving to the next line.
    Up,
    /// The machine does not say.
    Unknown,
}

const DOWN: Color32 = Color32::from_rgb(0xe0, 0x30, 0x30);
const UP: Color32 = Color32::from_rgb(0x20, 0x80, 0xe0);
const UNKNOWN: Color32 = Color32::from_rgb(0xe0, 0x90, 0x20);

/// A cross with a dot (red) while the tool works, with an open ring (blue) while it is up, orange when it is not known. The white
/// round it keeps it seen on every drawing.
pub fn paint(painter: &Painter, at: Pos2, tool: ToolAt) {
    let colour = match tool {
        ToolAt::Down => DOWN,
        ToolAt::Up => UP,
        ToolAt::Unknown => UNKNOWN,
    };
    let (r, arm) = (6.0, 13.0);
    let cross = |w: f32, c: Color32| {
        for d in [egui::vec2(1.0, 0.0), egui::vec2(-1.0, 0.0), egui::vec2(0.0, 1.0), egui::vec2(0.0, -1.0)] {
            painter.line_segment([at + d * r, at + d * arm], Stroke::new(w, c));
        }
    };
    cross(4.0, Color32::WHITE);
    cross(2.0, colour);
    if tool == ToolAt::Up {
        painter.circle_stroke(at, r, Stroke::new(4.5, Color32::WHITE));
        painter.circle_stroke(at, r, Stroke::new(2.0, colour));
    } else {
        painter.circle_filled(at, r + 1.5, Color32::WHITE);
        painter.circle_filled(at, r, colour);
    }
}

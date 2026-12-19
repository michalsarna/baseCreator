//! A mouse button let go without the window hearing of it. The window library drops the release when the pointer has left the
//! window (it knows no place for it), and a release over another window of the program goes to that one: egui then takes the
//! button for pressed, and the selection frame, a slider or an object follows the pointer with nothing pressed. This plugin asks
//! the system whether a button is down at all and, when none is, gives the window the release it has missed.
use egui::{Context, Event, PointerButton, RawInput, ViewportId};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How long the system has to say that nothing is pressed before the release is made up: one that is on its way comes first.
const WAIT: Duration = Duration::from_millis(80);
/// And in how many frames.
const FRAMES: u32 = 3;

const BUTTONS: [PointerButton; 5] = [PointerButton::Primary, PointerButton::Secondary, PointerButton::Middle, PointerButton::Extra1, PointerButton::Extra2];

/// Is any mouse button down, by what the system says? `None` where it cannot be asked.
fn system_says_down() -> Option<bool> {
    #[cfg(target_os = "macos")]
    return Some(objc2_app_kit::NSEvent::pressedMouseButtons() != 0);
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1, VK_XBUTTON2};
        // The highest bit: down now. Any of them counts, so swapped buttons need no care.
        // SAFETY: the call only reads the state of a key.
        return Some([VK_LBUTTON, VK_RBUTTON, VK_MBUTTON, VK_XBUTTON1, VK_XBUTTON2].iter().any(|k| unsafe { GetAsyncKeyState(i32::from(*k)) } < 0));
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    None
}

struct LostRelease {
    down: Box<dyn Fn() -> Option<bool> + Send + Sync>,
    wait: Duration,
    /// For each window: since when, and in how many frames, the button is down only in its own opinion.
    odd: HashMap<ViewportId, (Instant, u32)>,
}

/// Switch it on, for the running program only (a test presses buttons the system knows nothing of).
pub fn install(ctx: &Context) {
    ctx.add_plugin(LostRelease { down: Box::new(system_says_down), wait: WAIT, odd: HashMap::new() });
}

impl egui::Plugin for LostRelease {
    fn debug_name(&self) -> &'static str {
        "lost_release"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let id = input.viewport_id;
        // A finger is not a button of the mouse: egui makes its presses from the touches.
        let (held, at, gone, modifiers) = ctx.input_for(id, |i| {
            let held: Vec<PointerButton> = if i.any_touches() { vec![] } else { BUTTONS.into_iter().filter(|b| i.pointer.button_down(*b)).collect() };
            (held, i.pointer.interact_pos().or(i.pointer.latest_pos()).or(i.pointer.press_origin()), i.pointer.latest_pos().is_none(), i.modifiers)
        });
        let heard = input.events.iter().any(|e| matches!(e, Event::PointerButton { .. } | Event::Touch { .. }));
        if held.is_empty() || heard {
            self.odd.remove(&id);
            return;
        }
        match (self.down)() {
            None => {}
            Some(true) => {
                self.odd.remove(&id);
                // Outside the window nothing tells of the release: look again.
                if gone {
                    ctx.request_repaint_after_for(Duration::from_millis(100), id);
                }
            }
            Some(false) => {
                let (since, frames) = self.odd.entry(id).or_insert((Instant::now(), 0));
                *frames += 1;
                if *frames >= FRAMES && since.elapsed() >= self.wait {
                    self.odd.remove(&id);
                    let pos = at.unwrap_or_default();
                    // Before what else came: the pointer has moved since with nothing pressed.
                    input.events.splice(0..0, held.into_iter().map(|button| Event::PointerButton { pos, button, pressed: false, modifiers }));
                    if gone {
                        // The release put the pointer back into the window.
                        input.events.push(Event::PointerGone);
                    }
                } else {
                    ctx.request_repaint_after_for(Duration::from_millis(30), id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, Rect, Sense};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    fn button(at: egui::Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() }
    }

    /// Runs frames with the plugin and returns, for each, whether the area is dragged.
    fn run(system: Arc<AtomicBool>, plugin: bool, frames: Vec<Vec<Event>>) -> Vec<bool> {
        let ctx = Context::default();
        if plugin {
            ctx.add_plugin(LostRelease { down: Box::new(move || Some(system.load(Ordering::Relaxed))), wait: Duration::ZERO, odd: HashMap::new() });
        }
        let mut seen = vec![];
        for events in frames {
            let mut out = ctx.run_ui(RawInput { events, screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 300.0))), ..Default::default() }, |ui| {
                seen.push(ui.allocate_rect(Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 300.0)), Sense::click_and_drag()).dragged());
            });
            out.textures_delta.clear();
        }
        seen
    }

    /// Pressed, dragged out of the window and let go there: the window hears only that the pointer left and came back.
    fn out_and_back() -> Vec<Vec<Event>> {
        let (a, b, c) = (pos2(50.0, 50.0), pos2(150.0, 150.0), pos2(200.0, 100.0));
        let mut v = vec![vec![Event::PointerMoved(a)], vec![button(a, true)], vec![Event::PointerMoved(b)], vec![Event::PointerGone]];
        v.extend((0..6).map(|i| vec![Event::PointerMoved(c + vec2(i as f32, 0.0))]));
        v
    }

    #[test]
    fn a_button_let_go_outside_the_window_ends_the_drag() {
        let up = Arc::new(AtomicBool::new(false));
        let without = run(up.clone(), false, out_and_back());
        assert!(without[2] && *without.last().unwrap(), "egui alone goes on dragging: {without:?}");
        let with = run(up, true, out_and_back());
        assert!(with[2] && !with.last().unwrap(), "{with:?}");
    }

    #[test]
    fn a_button_still_held_goes_on_dragging_also_after_the_pointer_was_outside() {
        let with = run(Arc::new(AtomicBool::new(true)), true, out_and_back());
        assert!(with[2] && *with.last().unwrap(), "{with:?}");
    }

    #[test]
    fn nothing_is_made_up_while_no_button_is_held() {
        let a = pos2(50.0, 50.0);
        let frames = (0..8).map(|i| vec![Event::PointerMoved(a + vec2(i as f32, 0.0))]).collect();
        assert!(run(Arc::new(AtomicBool::new(false)), true, frames).iter().all(|d| !d));
    }
}

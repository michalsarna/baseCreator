//! A 3D mouse (3Dconnexion SpaceMouse, SpaceNavigator and the like) for the 3D views: twisting the cap turns the object round, tilting
//! it forward and back tips it, pushing it left and right or lifting and pressing it moves the view, and pulling or pushing it zooms.
//! The way of the 3D mouse of SolidCraft (`crates/space-mouse`, MIT or Apache-2.0): the reports of the device read as HID, without
//! the driver of the maker.
//!
//! The device is looked for when a 3D view is first shown, on a thread of its own, and again every few seconds while there is none;
//! without one nothing happens. Not on FreeBSD (no HID library there).
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The vendors of 3D mice: 3Dconnexion, and Logitech for the older ones (those only with the usage of a multi-axis controller).
const VENDOR_3DCONNEXION: u16 = 0x256f;
const VENDOR_LOGITECH: u16 = 0x046d;
/// The generic desktop page and its multi-axis controller.
const USAGE_PAGE_DESKTOP: u16 = 0x01;
const USAGE_MULTI_AXIS: u16 = 0x08;
/// The full reach of an axis in the reports (about ±350).
const FULL: f32 = 350.0;
/// Under this (of the full reach) an axis is at rest.
const DEAD: f32 = 0.04;

/// The six axes: moved along x (right), y (towards the person), z (up), and turned round them; each -1 to 1.
pub type Axes = [f32; 6];

struct State {
    started: bool,
    axes: Axes,
    at: Option<Instant>,
    ctx: Option<egui::Context>,
}

static STATE: Mutex<State> = Mutex::new(State { started: false, axes: [0.0; 6], at: None, ctx: None });

/// Read one report into `axes`: report 1 is the move (and in newer devices the turn after it), report 2 the turn. True when it
/// was one of them.
pub fn parse(report: &[u8], axes: &mut Axes) -> bool {
    let val = |i: usize| -> Option<f32> { Some((i16::from_le_bytes([*report.get(i)?, *report.get(i + 1)?]) as f32 / FULL).clamp(-1.0, 1.0)) };
    match report.first() {
        Some(1) => {
            let (Some(x), Some(y), Some(z)) = (val(1), val(3), val(5)) else { return false };
            axes[0..3].copy_from_slice(&[x, y, z]);
            if let (Some(a), Some(b), Some(c)) = (val(7), val(9), val(11)) {
                axes[3..6].copy_from_slice(&[a, b, c]);
            }
            true
        }
        Some(2) => {
            let (Some(a), Some(b), Some(c)) = (val(1), val(3), val(5)) else { return false };
            axes[3..6].copy_from_slice(&[a, b, c]);
            true
        }
        _ => false,
    }
}

/// Whether a device of the list is a 3D mouse.
pub fn is_3d_mouse(vendor: u16, usage_page: u16, usage: u16) -> bool {
    usage_page == USAGE_PAGE_DESKTOP && usage == USAGE_MULTI_AXIS && (vendor == VENDOR_3DCONNEXION || vendor == VENDOR_LOGITECH)
}

#[cfg(not(target_os = "freebsd"))]
fn run() {
    let mut api: Option<hidapi::HidApi> = None;
    loop {
        let found = match api.as_mut() {
            Some(a) => a.refresh_devices().ok().map(|_| a),
            None => {
                api = hidapi::HidApi::new().ok();
                api.as_mut()
            }
        }
        .and_then(|a| {
            let info = a.device_list().find(|d| is_3d_mouse(d.vendor_id(), d.usage_page(), d.usage()))?.clone();
            info.open_device(a).ok()
        });
        let Some(dev) = found else {
            std::thread::sleep(Duration::from_secs(4));
            continue;
        };
        let mut buf = [0u8; 64];
        let mut axes = [0.0f32; 6];
        loop {
            match dev.read_timeout(&mut buf, 250) {
                Ok(0) => {}
                Ok(n) => {
                    if parse(&buf[..n], &mut axes) {
                        let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
                        st.axes = axes;
                        st.at = Some(Instant::now());
                        if let Some(ctx) = &st.ctx {
                            ctx.request_repaint();
                        }
                    }
                }
                // Unplugged: look for it again.
                Err(_) => break,
            }
        }
        STATE.lock().unwrap_or_else(|e| e.into_inner()).axes = [0.0; 6];
    }
}

/// How the 3D mouse is held now (each axis -1 to 1, the ones at rest 0), or `None` when it is at rest or there is none. The first
/// call starts looking for the device.
pub fn motion(ctx: &egui::Context) -> Option<Axes> {
    let mut st = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !st.started && !cfg!(test) {
        st.started = true;
        st.ctx = Some(ctx.clone());
        #[cfg(not(target_os = "freebsd"))]
        {
            let _ = std::thread::Builder::new().name("3d-mouse".into()).spawn(run);
        }
    }
    // A device that stopped sending is at rest (some send nothing when let go).
    if st.at.is_none_or(|t| t.elapsed() > Duration::from_millis(300)) {
        return None;
    }
    let axes = st.axes.map(|v| if v.abs() < DEAD { 0.0 } else { v });
    axes.iter().any(|v| *v != 0.0).then_some(axes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reports_give_the_six_axes() {
        let mut a = [0.0; 6];
        // Report 1 of an older device: the move alone.
        assert!(parse(&[1, 94, 1, 0x92, 0xfe, 0, 0], &mut a));
        assert!((a[0] - 350.0 / FULL).abs() < 1e-6 && a[1] == -1.0 && a[2] == 0.0, "{a:?}");
        // Report 2: the turn.
        assert!(parse(&[2, 0, 0, 175, 0, 0, 0], &mut a));
        assert!((a[4] - 0.5).abs() < 1e-6 && a[0] == 1.0, "the move is kept");
        // A newer device sends both in report 1.
        let mut b = [0.0; 6];
        assert!(parse(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x5e, 0x01], &mut b));
        assert!((b[5] - 1.0).abs() < 1e-6);
        assert!(!parse(&[3, 1, 0], &mut b), "buttons are not axes");
        assert!(!parse(&[1, 1], &mut b), "too short");
    }

    #[test]
    fn a_3d_mouse_is_known_by_its_vendor_and_usage() {
        assert!(is_3d_mouse(0x256f, 1, 8));
        assert!(is_3d_mouse(0x046d, 1, 8), "an older SpaceNavigator");
        assert!(!is_3d_mouse(0x046d, 1, 6), "a Logitech keyboard");
        assert!(!is_3d_mouse(0x1234, 1, 8), "a joystick of another maker");
    }
}

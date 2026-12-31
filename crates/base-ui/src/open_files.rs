//! The project files (`.cre`) and this computer: the files the system hands to the program and the program the system opens
//! them with.
//!
//! **Files handed over.** Linux, FreeBSD and Windows start the program with the file as its first argument. macOS sends it to the
//! running program instead (also to one it starts for it), as the message `application:openURLs:` to the delegate of the
//! application. The delegate of winit has no such method, so [`listen`] adds it, after the event loop of winit is built and before
//! it runs: the files that come before the first frame wait in a queue, [`take`] gives them to the program at each frame.
//!
//! **The program of the files.** The installer of Windows makes the program it installs the one of `.cre` files. macOS and Linux
//! have no installer that runs code, so the program does it itself the first time a version runs ([`claim_once`]): the program
//! installed (or updated) last takes the files, as on Windows.
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static OPENED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static CONTEXT: OnceLock<egui::Context> = OnceLock::new();

/// The context to wake when a file comes while the program waits for input.
pub fn set_context(ctx: &egui::Context) {
    let _ = CONTEXT.set(ctx.clone());
}

/// Files the system handed to the program, to be opened.
pub fn push(paths: Vec<PathBuf>) {
    if paths.is_empty() {
        return;
    }
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).extend(paths);
    if let Some(ctx) = CONTEXT.get() {
        ctx.request_repaint();
    }
}

/// Bring the window to the front, out of the dock or the task bar too: the program was started again (see `crate::one_copy`).
pub fn come_to_front() {
    if let Some(ctx) = CONTEXT.get() {
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    }
}

/// The files handed over since the last call, in their order.
pub fn take() -> Vec<PathBuf> {
    std::mem::take(&mut *OPENED.lock().unwrap_or_else(|e| e.into_inner()))
}

/// macOS: give the delegate of the application the method of the files the system opens with the program. Call it after the event
/// loop of winit is built (that makes the delegate) and before it runs; false when the delegate is not there. Elsewhere it does
/// nothing (the file comes as an argument).
pub fn listen() -> bool {
    #[cfg(target_os = "macos")]
    {
        mac::listen()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// The first time a version of the program runs, make it the program of the project files (macOS and Linux, see the top of the
/// module). `claimed` is the version that did it last (kept with the options); a version from a build of the sources does nothing.
pub fn claim_once(claimed: &mut String, program: base_core::programs::Program, version: &str) {
    if claimed == version {
        return;
    }
    if claim(program) {
        *claimed = version.to_string();
    }
}

/// Make `program` the one of the project files; false when this is not an installed program (or the system said no).
fn claim(program: base_core::programs::Program) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    #[cfg(target_os = "macos")]
    {
        // Only a program in its .app folder is known to the system by its identifier.
        exe.to_string_lossy().contains(".app/Contents/MacOS/") && mac::claim(program.bundle)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // A program installed from its package: /usr/bin/<name> with /usr/share/applications/<name>.desktop.
        let desktop = format!("{}.desktop", program.exe);
        if !exe.starts_with("/usr") || !std::path::Path::new("/usr/share/applications").join(&desktop).is_file() {
            return false;
        }
        std::process::Command::new("xdg-mime").args(["default", &desktop, "application/x-creator-project"]).status().is_ok_and(|s| s.success())
    }
    #[cfg(windows)]
    {
        // The installer does it.
        let _ = (exe, program);
        false
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::sel;
    use objc2_foundation::{NSArray, NSString, NSURL};
    use std::path::PathBuf;

    /// `- (void)application:(NSApplication *)app openURLs:(NSArray<NSURL *> *)urls`
    unsafe extern "C-unwind" fn open_urls(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut NSArray<NSURL>) {
        // SAFETY: AppKit hands over an array of URLs (or nothing).
        let Some(urls) = (unsafe { urls.as_ref() }) else { return };
        let paths = (0..urls.count()).filter_map(|i| urls.objectAtIndex(i).path()).map(|p| PathBuf::from(p.to_string())).collect();
        super::push(paths);
    }

    pub fn listen() -> bool {
        let Some(class) = AnyClass::get(c"WinitApplicationDelegate") else { return false };
        type OpenUrls = unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>);
        // SAFETY: the method takes what its types say (`v@:@@`: no result, the object, the selector and two objects).
        let imp: Imp = unsafe { std::mem::transmute::<OpenUrls, Imp>(open_urls) };
        let class = class as *const AnyClass as *mut AnyClass;
        unsafe { objc2::ffi::class_addMethod(class, sel!(application:openURLs:), imp, c"v@:@@".as_ptr()) }.as_bool()
    }

    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn LSSetDefaultRoleHandlerForContentType(content_type: *const NSString, role: u32, bundle_id: *const NSString) -> i32;
    }

    /// The type of the project files, declared by every program in its Info.plist.
    const PROJECT_TYPE: &str = "io.github.michalsarna.creator-project";
    const ALL_ROLES: u32 = 0xFFFF_FFFF;

    pub fn claim(bundle: &str) -> bool {
        let (kind, id) = (NSString::from_str(PROJECT_TYPE), NSString::from_str(bundle));
        // SAFETY: an NSString is a CFString (toll-free bridged); both live through the call.
        unsafe { LSSetDefaultRoleHandlerForContentType(&*kind, ALL_ROLES, &*id) == 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_handed_over_are_taken_once_in_their_order() {
        push(vec![PathBuf::from("/a.cre"), PathBuf::from("/b.cre")]);
        push(vec![]);
        assert_eq!(take(), vec![PathBuf::from("/a.cre"), PathBuf::from("/b.cre")]);
        assert!(take().is_empty());
    }

    #[test]
    fn a_build_of_the_sources_does_not_take_the_files() {
        // The tests run outside an installed program: nothing is changed and the version is not marked.
        let mut claimed = String::new();
        claim_once(&mut claimed, base_core::programs::ALL[0], "v9.9.9");
        assert_eq!(claimed, "");
        let mut done = "v9.9.9".to_string();
        claim_once(&mut done, base_core::programs::ALL[0], "v9.9.9");
        assert_eq!(done, "v9.9.9");
    }
}

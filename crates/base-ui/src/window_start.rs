//! The window of a program is opened: drawn with OpenGL, as always, and on Windows with DirectX 12 when OpenGL 2 is not there (a
//! virtual machine, a remote desktop, a computer with only the basic display driver). DirectX 12 comes with Windows and draws on the
//! processor when there is no graphics card for it. When neither works a message says so: a program that ends without a word cannot
//! be told from one that is broken.
//!
//! `CREATOR_WINDOW=directx` in the environment leaves OpenGL out, for a driver that opens the window but draws it wrong.

/// Open the window and run the program until it is closed (`eframe::run_native`, with the second way of drawing on Windows).
pub fn run(name: &str, options: eframe::NativeOptions, creator: eframe::AppCreator<'_>) -> eframe::Result {
    // Not the default of eframe: that is wgpu as soon as it is built in.
    let options = eframe::NativeOptions { renderer: eframe::Renderer::Glow, ..options };
    #[cfg(windows)]
    return windows(name, options, creator);
    #[cfg(not(windows))]
    eframe::run_native(name, options, creator)
}

#[cfg(windows)]
fn windows(name: &str, options: eframe::NativeOptions, creator: eframe::AppCreator<'_>) -> eframe::Result {
    // The program is made only after the window can be drawn, so when OpenGL fails the creator is still here for the second try.
    let creator = std::rc::Rc::new(std::cell::RefCell::new(Some(creator)));
    let once = || -> eframe::AppCreator<'_> {
        let creator = creator.clone();
        Box::new(move |cc| match creator.borrow_mut().take() {
            Some(make) => make(cc),
            None => Err("the program was started already".into()),
        })
    };
    let directx = eframe::NativeOptions { renderer: eframe::Renderer::Wgpu, ..options.clone() };
    let mut why = String::new();
    if !std::env::var("CREATOR_WINDOW").is_ok_and(|v| v.eq_ignore_ascii_case("directx")) {
        match eframe::run_native(name, options, once()) {
            Err(e) if no_opengl(&e) => why = format!("OpenGL: {e}\n"),
            done => return done,
        }
    }
    eprintln!("{why}The window is drawn with DirectX 12");
    let done = eframe::run_native(name, directx, once());
    // Only when the window never opened: an error of the running program is not about the graphics.
    if let (Err(e), true) = (&done, creator.borrow().is_some()) {
        why += &format!("DirectX 12: {e}");
        eprintln!("{why}");
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(format!("{name} cannot open its window"))
            .set_description(format!("{name} needs OpenGL 2 or DirectX 12 to draw its window, and neither works on this computer. A newer driver of the graphics card usually helps.\n\n{why}"))
            .show();
    }
    done
}

/// Whether the window could not be drawn because of OpenGL (and not for a reason that DirectX does not change).
#[cfg(windows)]
fn no_opengl(e: &eframe::Error) -> bool {
    matches!(e, eframe::Error::OpenGL(_) | eframe::Error::Glutin(_) | eframe::Error::NoGlutinConfigs(..))
}

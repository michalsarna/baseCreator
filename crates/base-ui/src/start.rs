//! The start screen's header and the language / colour scheme row, and the window icon and logo of an application.
use crate::i18n::{tr, Lang};
use crate::theme::{self, Scheme};
use egui::RichText;

/// Decode a PNG into a texture (the logo of the title bar, the start screen and the About window).
pub fn load_logo(ctx: &egui::Context, png: &[u8], name: &str) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color, egui::TextureOptions::LINEAR))
}

/// Decode a PNG into the icon of the window.
pub fn window_icon(png: &[u8]) -> Option<egui::IconData> {
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    Some(egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() })
}

/// The logo, the name and the version at the top of the start screen.
pub fn start_header(ui: &mut egui::Ui, logo: Option<&egui::TextureHandle>, name: &str, version: &str) {
    ui.add_space((ui.available_height() * 0.06).max(12.0));
    if let Some(logo) = logo {
        ui.image((logo.id(), egui::vec2(144.0, 144.0)));
    }
    ui.label(RichText::new(name).size(28.0).strong());
    ui.label(RichText::new(version).color(theme::text_dim()));
}

/// The two selection boxes at the bottom of the start screen. Returns what the user changed.
pub fn start_prefs(ui: &mut egui::Ui, lang: Lang, scheme: Scheme) -> (Option<Lang>, Option<Scheme>) {
    let (mut l, mut s) = (lang, scheme);
    ui.horizontal(|ui| {
        // centre the two combo boxes
        ui.add_space(((ui.available_width() - 360.0) / 2.0).max(0.0));
        ui.label(tr("Language"));
        egui::ComboBox::from_id_salt("start_lang").selected_text(l.name()).show_ui(ui, |ui| {
            for x in Lang::ALL {
                ui.selectable_value(&mut l, x, x.name());
            }
        });
        ui.add_space(12.0);
        ui.label(tr("Colour scheme"));
        egui::ComboBox::from_id_salt("start_scheme").selected_text(tr(s.label())).show_ui(ui, |ui| {
            for x in Scheme::available() {
                ui.selectable_value(&mut s, x, tr(x.label()));
            }
        });
    });
    ((l != lang).then_some(l), (s != scheme).then_some(s))
}

/// The pictures of the recent projects shown so far, by file and the time it was changed (`None`: the file has none).
#[derive(Clone, Default)]
struct Thumbs(std::sync::Arc<std::sync::Mutex<std::collections::HashMap<(std::path::PathBuf, Option<std::time::SystemTime>), Option<egui::TextureHandle>>>>);

/// The picture a project file keeps of its drawing (see `base_core::thumbnail`), as a texture; read once for a file as it is.
pub fn project_thumbnail(ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
    let changed = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let thumbs: Thumbs = ctx.data_mut(|d| d.get_temp_mut_or_default::<Thumbs>(egui::Id::unique("project_thumbnails")).clone());
    let mut map = thumbs.0.lock().unwrap_or_else(|e| e.into_inner());
    map.entry((path.to_path_buf(), changed))
        .or_insert_with(|| {
            let png = base_core::thumbnail::of_file(path)?;
            let img = image::load_from_memory(&png).ok()?.to_rgba8();
            let c = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
            Some(ctx.load_texture(format!("thumbnail-{}", path.display()), c, egui::TextureOptions::LINEAR))
        })
        .clone()
}

/// A button of the list of recent projects on the start screen: the small picture of the drawing (when the file has one) and the
/// name; the bigger picture and the place of the file show over it.
pub fn recent_button(ui: &mut egui::Ui, path: &std::path::Path) -> egui::Response {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let thumb = project_thumbnail(ui.ctx(), path);
    let r = match &thumb {
        Some(t) => {
            let h = 22.0;
            let size = t.size_vec2();
            let img = egui::Image::new((t.id(), egui::vec2(h * size.x / size.y.max(1.0), h)));
            ui.add_sized([ui.available_width(), 30.0], egui::Button::image_and_text(img, name))
        }
        None => ui.add_sized([ui.available_width(), 24.0], egui::Button::new(name)),
    };
    r.on_hover_ui(|ui| {
        if let Some(t) = &thumb {
            let size = t.size_vec2();
            ui.add(egui::Image::new((t.id(), size * (160.0 / size.x.max(size.y).max(1.0)))));
        }
        ui.label(path.display().to_string());
    })
}

/// After a project was saved to `path`: on a Mac its icon in the Finder becomes the picture of its drawing (kept in the file, see
/// `base_core::thumbnail`), as the file browsers of Linux show it with the thumbnailer of the program. Nothing elsewhere, and nothing
/// for a protected project or an empty drawing (the icon of the kind of file stays).
pub fn set_file_icon(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    {
        use objc2::AllocAnyThread as _;
        use objc2_app_kit::{NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
        use objc2_foundation::{NSData, NSString};
        let Some(png) = base_core::thumbnail::of_file(path) else { return };
        let Some(full) = std::fs::canonicalize(path).ok().map(|p| p.display().to_string()) else { return };
        let data = NSData::with_bytes(&png);
        if let Some(img) = NSImage::initWithData(NSImage::alloc(), &data) {
            NSWorkspace::sharedWorkspace().setIcon_forFile_options(Some(&img), &NSString::from_str(&full), NSWorkspaceIconCreationOptions(0));
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = path;
}

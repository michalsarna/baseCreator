//! A check of the 3D view drawn by the graphics card (`base_ui::gl3d`) against the picture drawn on the processor
//! (`base_ui::raster3d`), in a real window with OpenGL: a block with a pocket on its top and a window through a side, a screenshot of
//! the window, the share of the pixels that differ. Run it by hand (it opens a window for a second):
//!   cargo run -p basecreator --example gl3d_check -- <folder for the pictures>
use base_core::faces::Solid;
use base_ui::view3d::{self, Camera, Carved, FaceFrame, Projector, SolidFace, SolidView};
use eframe::egui;
use std::cell::RefCell;

/// A face carved by a square hole `depth` deep, `half` mm round (`x`, `y`).
struct Hole(f64, f64, f64, f64);
impl Carved for Hole {
    fn depth_at(&self, x: f64, y: f64) -> f64 {
        if (x - self.0).abs() < self.2 && (y - self.1).abs() < self.2 { self.3 } else { 0.0 }
    }
    fn step(&self) -> f64 {
        0.5
    }
    fn deepest(&self) -> f64 {
        self.3
    }
}

struct Check {
    frames: u32,
    out: std::path::PathBuf,
    cache: RefCell<Option<(u64, egui::TextureHandle)>>,
    rect: Option<egui::Rect>,
    done: bool,
    shot: std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<egui::ColorImage>>>>,
}

impl Check {
    fn scene<R>(&self, f: impl FnOnce(&SolidView, &FaceFrame) -> R) -> R {
        let solid = Solid::block(60.0, 40.0, 30.0);
        let fr = FaceFrame::of(&solid, 0);
        let (pocket, window) = (Hole(20.0, 20.0, 8.0, 6.0), Hole(30.0, 15.0, 6.0, 60.0));
        let faces = (0..solid.count())
            .map(|j| {
                let face = solid.face(j);
                let carved = match j {
                    0 => Some(&pocket as &dyn Carved),
                    2 => Some(&window as &dyn Carved),
                    _ => None,
                };
                SolidFace { carved, to_view: fr.moves[j], size: [face.w, face.h], depth: face.depth, letter: Solid::letter(j) }
            })
            .collect();
        let view = SolidView { faces, shown: 0, colour: [200, 160, 120], key: 7, cache: &self.cache };
        f(&view, &fr)
    }
}

fn save(path: &std::path::Path, w: usize, h: usize, px: &[egui::Color32]) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for c in px {
        out.extend([c.r(), c.g(), c.b()]);
    }
    std::fs::write(path, out).expect("the picture is written");
}

impl eframe::App for Check {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::BLACK)).show(ui, |ui| {
            let rect = ui.max_rect();
            self.rect = Some(rect);
            let painter = ui.painter_at(rect);
            self.scene(|view, fr| {
                let (target, radius) = fr.framing();
                let pj = Projector::new(&Camera::default(), target, radius, rect);
                view3d::draw_solid(&painter, &pj, view, 3, false);
            });
        });
        self.frames += 1;
        if self.frames == 5 {
            let into = self.shot.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| *into.lock().unwrap() = Some(img))));
        }
        let shot = self.shot.lock().unwrap().clone();
        if let (Some(shot), Some(rect), false) = (shot, self.rect, self.done) {
            self.done = true;
            let ppp = ctx.pixels_per_point();
            let (w, h) = (shot.resolution()[0], shot.resolution()[1]);
            save(&self.out.join("gl3d_gpu.ppm"), w, h, shot.pixels());
            let cpu = self.scene(|view, fr| {
                let (target, radius) = fr.framing();
                let pj = Projector::new(&Camera::default(), target, radius, rect);
                base_ui::raster3d::solid_picture_raster(&pj, view, rect, ppp, (rect.width() * ppp) as usize, (rect.height() * ppp) as usize, view3d::quality_detail(3))
            });
            save(&self.out.join("gl3d_cpu.ppm"), cpu.resolution()[0], cpu.resolution()[1], cpu.pixels());
            // The window of the screenshot from the corner of the view.
            let (x0, y0) = ((rect.min.x * ppp) as usize, (rect.min.y * ppp) as usize);
            let (mut seen, mut differ) = (0usize, 0usize);
            for j in 0..cpu.resolution()[1].min(h.saturating_sub(y0)) {
                for i in 0..cpu.resolution()[0].min(w.saturating_sub(x0)) {
                    let c = cpu.pixels()[j * cpu.resolution()[0] + i];
                    let g = shot.pixels()[(j + y0) * w + i + x0];
                    let c = if c.a() == 0 { egui::Color32::BLACK } else { c };
                    if c != egui::Color32::BLACK || g != egui::Color32::BLACK {
                        seen += 1;
                        if (0..3).any(|k| (c.to_array()[k] as i32 - g.to_array()[k] as i32).abs() > 24) {
                            differ += 1;
                        }
                    }
                }
            }
            println!("graphics card: {} ({}); {differ} of {seen} pixels differ ({:.2}%)", if base_ui::gl3d::failed() { "FAILED" } else { "drawn" }, if base_ui::gl3d::active() { "on" } else { "off" }, 100.0 * differ as f64 / seen.max(1) as f64);
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result {
    let out = std::env::args().nth(1).map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let opts = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]), renderer: eframe::Renderer::Glow, ..Default::default() };
    eframe::run_native(
        "gl3d check",
        opts,
        Box::new(move |cc| {
            base_ui::gl3d::offer(cc.gl.is_some());
            Ok(Box::new(Check { frames: 0, out, cache: RefCell::new(None), rect: None, done: false, shot: Default::default() }))
        }),
    )
}

//! The small picture of a project kept in its file (the way SolidCraft keeps one in a design, for file browsers): the outlines of
//! the drawing, dark on a light card, at most 256 pixels a side. A program saves it with the project ([`crate::project`]); the start
//! screen of the programs shows it without opening the project. (The Finder and the file browsers of Linux show the icon of the
//! program that created the project instead: [`crate::file_icon`].)
//!
//! A protected project keeps its picture inside the encrypted text, so nothing of a protected drawing is seen without a password.
use crate::geom::Polyline;
use crate::scene::Scene;

/// The biggest side of the picture, in pixels.
pub const SIZE: u32 = 256;
/// The top-level key of the picture in a project file.
pub const KEY: &str = "thumbnail";
/// How much of the start of a file is read for its picture (the picture is written first).
const HEAD: usize = 512 * 1024;
/// The most shapes drawn (a huge drawing is drawn by its first shapes; the picture is small anyway).
const MAX_SHAPES: usize = 20_000;

/// The picture of `scene` as PNG: the outlines of its shapes fitted into [`SIZE`] pixels with a margin. `None` for an empty drawing.
pub fn png(scene: &Scene) -> Option<Vec<u8>> {
    png_sized(scene, SIZE)
}

/// The picture of `scene` as PNG, at most `size` pixels a side.
pub fn png_sized(scene: &Scene, size: u32) -> Option<Vec<u8>> {
    // A nesting area is only a place to nest shapes in: never written out.
    let scene = &*scene.without_nest_areas();
    let polys: Vec<Polyline> = scene.shapes.iter().take(MAX_SHAPES).flat_map(|s| s.polys_tol(0.2)).filter(|p| p.pts.len() >= 2).collect();
    let b = polys.iter().filter_map(|p| p.bounds()).reduce(crate::geom::Rect::union)?;
    let (w, h) = ((b.max.x - b.min.x).max(1e-6), (b.max.y - b.min.y).max(1e-6));
    let margin = 10.0;
    let k = ((size.max(32) as f64 - 2.0 * margin) / w.max(h)).min(64.0);
    let (iw, ih) = (((w * k) + 2.0 * margin).ceil() as u32, ((h * k) + 2.0 * margin).ceil() as u32);
    let mut img = image::RgbaImage::from_pixel(iw, ih, image::Rgba([246, 244, 240, 255]));
    let at = |x: f64, y: f64| ((x - b.min.x) * k + margin, (y - b.min.y) * k + margin);
    for p in &polys {
        let pts: Vec<(f64, f64)> = p.pts.iter().map(|q| at(q.x, q.y)).collect();
        let n = pts.len();
        let segs = if p.closed { n } else { n - 1 };
        for i in 0..segs {
            line(&mut img, pts[i], pts[(i + 1) % n]);
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// A line a pixel wide, smooth at its edges (Xiaolin Wu), darkening what is under it.
fn line(img: &mut image::RgbaImage, (mut x0, mut y0): (f64, f64), (mut x1, mut y1): (f64, f64)) {
    let (w, h) = (img.width() as i64, img.height() as i64);
    let mut plot = |x: i64, y: i64, c: f64| {
        if x >= 0 && y >= 0 && x < w && y < h {
            let p = img.get_pixel_mut(x as u32, y as u32);
            let ink = [40.0, 44.0, 52.0];
            for k in 0..3 {
                p.0[k] = (p.0[k] as f64 * (1.0 - c) + ink[k] * c).round() as u8;
            }
        }
    };
    let steep = (y1 - y0).abs() > (x1 - x0).abs();
    if steep {
        std::mem::swap(&mut x0, &mut y0);
        std::mem::swap(&mut x1, &mut y1);
    }
    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
        std::mem::swap(&mut y0, &mut y1);
    }
    let dx = x1 - x0;
    let g = if dx.abs() < 1e-9 { 1.0 } else { (y1 - y0) / dx };
    let (xs, xe) = (x0.round() as i64, x1.round() as i64);
    for x in xs..=xe {
        let y = y0 + g * (x as f64 - x0);
        let (yi, f) = (y.floor() as i64, y - y.floor());
        if steep {
            plot(yi, x, 1.0 - f);
            plot(yi + 1, x, f);
        } else {
            plot(x, yi, 1.0 - f);
            plot(x, yi + 1, f);
        }
    }
}

/// The picture kept in a project file, read from the start of the file only (a project may be big). `None` for a file without one,
/// a protected file and anything that is not a project.
pub fn of_file(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut head = Vec::with_capacity(HEAD);
    std::fs::File::open(path).ok()?.take(HEAD as u64).read_to_end(&mut head).ok()?;
    of_text(&String::from_utf8_lossy(&head))
}

/// The picture in the text of a project (or its start).
pub fn of_text(text: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    if crate::protect::is_sealed(text) {
        return None;
    }
    let key = format!("\"{KEY}\"");
    let at = text.find(&key)? + key.len();
    let rest = text[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    let png = base64::engine::general_purpose::STANDARD.decode(&rest[..end]).ok()?;
    png.starts_with(b"\x89PNG").then_some(png)
}

/// The thumbnailer of the programs for the file browsers of Linux (a `.thumbnailer` file names it):
/// `<program> --thumbnail <project> <picture.png> [size]` writes the icon of the program that created the project
/// ([`crate::file_icon`]), at most `size` pixels a side; nothing for a protected project (the icon of the kind of file stays).
/// Returns the exit code when the arguments ask for it, `None` otherwise (the program starts as usual).
pub fn cli(args: &[String]) -> Option<i32> {
    if args.get(1).map(String::as_str) != Some("--thumbnail") {
        return None;
    }
    let (Some(input), Some(output)) = (args.get(2), args.get(3)) else {
        eprintln!("usage: --thumbnail <project.cre> <picture.png> [size]");
        return Some(2);
    };
    let input = input.strip_prefix("file://").unwrap_or(input);
    let size: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(SIZE).clamp(16, 1024);
    let Some(png) = crate::file_icon::of_file(std::path::Path::new(input)) else { return Some(1) };
    let Ok(img) = image::load_from_memory(png) else { return Some(1) };
    let img = if img.width().max(img.height()) > size { img.thumbnail(size, size) } else { img };
    Some(if img.save_with_format(output, image::ImageFormat::Png).is_ok() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Kind, Scene};
    use crate::geom::Xf;

    #[test]
    fn the_picture_shows_the_outlines_and_fits_the_size() {
        let mut s = Scene::default();
        assert!(png(&s).is_none(), "nothing to draw");
        s.add(0, Kind::Rect { w: 100.0, h: 50.0 }, Xf::translate(10.0, 10.0));
        s.add(0, Kind::Ellipse { w: 30.0, h: 30.0 }, Xf::translate(40.0, 20.0));
        let png = png(&s).expect("a picture");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert!(img.width() == SIZE && img.height() < SIZE && img.height() > SIZE / 3, "{}×{}", img.width(), img.height());
        let dark = img.pixels().filter(|p| p.0[0] < 150).count();
        assert!(dark > 300, "the outlines are drawn: {dark}");
        // The middle of the rectangle is empty card.
        assert!(img.get_pixel(30, img.height() / 2).0[0] > 200);
    }

    /// The thumbnailer writes the icon of the program that created a project file at the size asked, and says when it cannot.
    #[test]
    fn the_thumbnailer_writes_the_icon_of_the_creator() {
        let dir = std::env::temp_dir().join(format!("thumbs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut s = Scene::default();
        s.add(0, Kind::Rect { w: 100.0, h: 50.0 }, Xf::translate(0.0, 0.0));
        let cre = dir.join("a.cre");
        let mut p = crate::project::Project::new(s);
        let none = dir.join("none.cre");
        std::fs::write(&none, p.to_json()).unwrap();
        p.authorship.stamp(crate::authorship::Signer { name: "", email: "", other: "", program: "MillCreator", version: "v1" }, 1_700_000_000, false);
        std::fs::write(&cre, p.to_json()).unwrap();
        let out = dir.join("a.png");
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(cli(&args(&["lc", "--thumbnail", &format!("file://{}", cre.display()), &out.display().to_string(), "128"])), Some(0));
        let img = image::open(&out).unwrap();
        assert_eq!((img.width(), img.height()), (128, 128));
        let icon = image::load_from_memory(crate::file_icon::program_icon("MillCreator").unwrap()).unwrap().thumbnail(128, 128);
        assert_eq!(img.to_rgba8(), icon.to_rgba8(), "the icon of MillCreator, which created it");
        assert_eq!(cli(&args(&["lc", "--thumbnail", &none.display().to_string(), &out.display().to_string()])), Some(1), "no creator");
        assert_eq!(cli(&args(&["lc", "--thumbnail", "/no/such.cre", &out.display().to_string()])), Some(1));
        assert_eq!(cli(&args(&["lc", "drawing.cre"])), None, "a file to open is not this");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod in_the_file {
    use crate::geom::Xf;
    use crate::project::Project;
    use crate::scene::{Kind, Scene};

    /// A saved project has its picture first; it is read from the start of the text, it is not kept as an unknown entry when the
    /// project is read and saved again, and a protected file shows none.
    #[test]
    fn the_picture_is_first_in_the_file_and_made_again_at_each_save() {
        let mut s = Scene::default();
        s.add(0, Kind::Rect { w: 40.0, h: 20.0 }, Xf::translate(0.0, 0.0));
        let json = Project::new(s).to_json();
        let first_keys: Vec<&str> = json.lines().take(3).collect();
        assert!(first_keys[2].trim_start().starts_with("\"thumbnail\""), "{first_keys:?}");
        assert!(super::of_text(&json).is_some_and(|png| png.starts_with(b"\x89PNG")));
        let again = Project::from_json(&json).unwrap().to_json();
        assert_eq!(again.matches("\"thumbnail\"").count(), 1, "one picture, not one more each save");
        assert_eq!(again, json);
        let sealed = crate::protect::Protection::with_kdf(&crate::protect::random_password(), None, crate::protect::Kdf { m_kib: 8, t: 1, p: 1 }).unwrap().seal(&json);
        assert!(super::of_text(&sealed).is_none(), "nothing of a protected drawing");
        assert!(Project::new(Scene::default()).to_json().find("\"thumbnail\"").is_none(), "an empty drawing has none");
    }
}

//! Clipart library: pictures you saved or downloaded (kept as SVG files with an index), and reading the answers
//! of the Iconify search service.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A picture in the user's library (the pictures shipped with the program are not listed here).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    /// File name stem inside the library folder (`<id>.svg`).
    pub id: String,
    pub name: String,
    pub category: String,
    /// Where it came from: a web address, or "file".
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub author: String,
}

/// The user's clipart: a folder with `index.json` and one SVG per picture.
#[derive(Debug)]
pub struct Library {
    dir: PathBuf,
    pub items: Vec<Clip>,
}

pub const DEFAULT_CATEGORY: &str = "My clipart";

/// Lowercase file-name friendly version of `s`.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "clip".into()
    } else {
        out.chars().take(48).collect()
    }
}

/// Check that `raw` is a usable SVG and make it self-contained (`currentColor` becomes black).
pub fn normalize_svg(raw: &str) -> Result<String, String> {
    if raw.len() > 2_000_000 {
        return Err("the picture is too large".into());
    }
    let text = raw.replace("currentColor", "#000000");
    if !text.contains("<svg") {
        return Err("this is not an SVG picture".into());
    }
    usvg::Tree::from_data(text.as_bytes(), &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| e.to_string())?;
    Ok(text)
}

impl Library {
    /// Open (or start) the library in `dir`. A missing or damaged index gives an empty library.
    pub fn open(dir: impl Into<PathBuf>) -> Library {
        let dir = dir.into();
        let items: Vec<Clip> = std::fs::read_to_string(dir.join("index.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let items = items.into_iter().filter(|c| Path::new(&dir_join(&dir, &c.id)).exists()).collect();
        Library { dir, items }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Read the index again: another program may have added or removed pictures in the shared folder.
    pub fn refresh(&mut self) {
        self.items = Library::open(self.dir.clone()).items;
    }

    /// Write the index. It goes to a temporary file first, so a program reading it at the same time never sees half of it.
    pub fn save(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(&self.items).map_err(|e| e.to_string())?;
        let tmp = self.dir.join(format!("index.json.{}.tmp", std::process::id()));
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, self.dir.join("index.json")).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    }

    pub fn svg(&self, id: &str) -> Option<String> {
        std::fs::read_to_string(dir_join(&self.dir, id)).ok()
    }

    /// Add a picture. The SVG is validated and stored; returns the new entry.
    pub fn add(&mut self, svg: &str, name: &str, category: &str, source: &str, license: &str, author: &str) -> Result<Clip, String> {
        let text = normalize_svg(svg)?;
        self.refresh();
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let base = slug(name);
        let mut id = base.clone();
        let mut n = 2;
        while self.items.iter().any(|c| c.id == id) || Path::new(&dir_join(&self.dir, &id)).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        std::fs::write(dir_join(&self.dir, &id), text).map_err(|e| e.to_string())?;
        let category = if category.trim().is_empty() { DEFAULT_CATEGORY } else { category.trim() };
        let clip = Clip { id, name: name.trim().to_string(), category: category.to_string(), source: source.to_string(), license: license.to_string(), author: author.to_string() };
        self.items.push(clip.clone());
        self.save()?;
        Ok(clip)
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        self.refresh();
        let _ = std::fs::remove_file(dir_join(&self.dir, id));
        self.items.retain(|c| c.id != id);
        self.save()
    }

    pub fn set_category(&mut self, id: &str, category: &str) -> Result<(), String> {
        self.refresh();
        if let Some(c) = self.items.iter_mut().find(|c| c.id == id) {
            c.category = if category.trim().is_empty() { DEFAULT_CATEGORY.into() } else { category.trim().into() };
        }
        self.save()
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), String> {
        self.refresh();
        if let Some(c) = self.items.iter_mut().find(|c| c.id == id) {
            if !name.trim().is_empty() {
                c.name = name.trim().into();
            }
        }
        self.save()
    }

    /// Categories used by the library, sorted.
    pub fn categories(&self) -> Vec<String> {
        let mut v: Vec<String> = self.items.iter().map(|c| c.category.clone()).collect();
        v.sort_by_key(|s| s.to_lowercase());
        v.dedup();
        v
    }
}

fn dir_join(dir: &Path, id: &str) -> String {
    dir.join(format!("{id}.svg")).to_string_lossy().to_string()
}

/// Answers of the Iconify search service (https://iconify.design), which indexes many open icon sets.
pub mod iconify {
    use serde::Deserialize;
    use std::collections::HashMap;

    pub const API: &str = "https://api.iconify.design";

    #[derive(Clone, Debug, PartialEq)]
    pub struct Hit {
        pub prefix: String,
        pub name: String,
        pub set_name: String,
        pub license_title: String,
        pub license_spdx: String,
        pub license_url: String,
        pub author: String,
    }

    impl Hit {
        pub fn key(&self) -> String {
            format!("{}:{}", self.prefix, self.name)
        }
        /// Page of the picture on the Iconify site.
        pub fn page_url(&self) -> String {
            format!("https://icon-sets.iconify.design/{}/{}/", self.prefix, self.name)
        }
        pub fn svg_url(&self, base: &str) -> String {
            format!("{base}/{}/{}.svg", self.prefix, self.name)
        }
        /// Licences that need no credit line in the finished product.
        pub fn needs_no_credit(&self) -> bool {
            let s = self.license_spdx.to_uppercase();
            ["CC0", "MIT", "ISC", "APACHE", "UNLICENSE", "0BSD", "PUBLIC"].iter().any(|k| s.contains(k)) && !s.contains("CC-BY")
        }
    }

    pub fn search_url(base: &str, query: &str, limit: u32) -> String {
        let enc: String = query.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        format!("{base}/search?query={enc}&limit={limit}")
    }

    /// The address of several pictures of one set.
    pub fn set_url(base: &str, prefix: &str, names: &[String]) -> String {
        format!("{base}/{prefix}.json?icons={}", names.join(","))
    }

    /// A set, or one picture in it (what a picture does not say is as the set has it).
    #[derive(Deserialize, Default)]
    struct Size {
        left: Option<f64>,
        top: Option<f64>,
        width: Option<f64>,
        height: Option<f64>,
    }
    #[derive(Deserialize)]
    struct Icon {
        body: String,
        #[serde(flatten)]
        size: Size,
    }
    /// Another name of a picture, perhaps turned or mirrored.
    #[derive(Deserialize)]
    struct Alias {
        parent: String,
        #[serde(default)]
        rotate: i64,
        #[serde(default, rename = "hFlip")]
        h_flip: bool,
        #[serde(default, rename = "vFlip")]
        v_flip: bool,
        #[serde(flatten)]
        size: Size,
    }
    #[derive(Deserialize)]
    struct Set {
        #[serde(default)]
        icons: HashMap<String, Icon>,
        #[serde(default)]
        aliases: HashMap<String, Alias>,
        #[serde(flatten)]
        size: Size,
    }

    /// The pictures `names` of an answer to [`set_url`] as SVG files; one that is not there is left out.
    pub fn parse_set(json: &str, names: &[String]) -> Result<Vec<(String, Vec<u8>)>, String> {
        let set: Set = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let svg = |name: &str| -> Option<String> {
            // From the name to the picture, with the turns on the way.
            let (mut at, mut chain) = (name, vec![]);
            while let Some(a) = set.aliases.get(at) {
                chain.push(a);
                at = &a.parent;
                if chain.len() > 8 {
                    return None;
                }
            }
            let icon = set.icons.get(at)?;
            let of = |get: fn(&Size) -> Option<f64>, other: f64| chain.iter().map(|a| &a.size).chain([&icon.size, &set.size]).find_map(get).unwrap_or(other);
            let (x, y, w, h) = (of(|s| s.left, 0.0), of(|s| s.top, 0.0), of(|s| s.width, 16.0), of(|s| s.height, 16.0));
            let (cx, cy) = (x + w / 2.0, y + h / 2.0);
            let mut body = icon.body.clone();
            let (mut vx, mut vy, mut vw, mut vh) = (x, y, w, h);
            for a in chain.iter().rev() {
                if a.h_flip || a.v_flip {
                    let (sx, sy) = (if a.h_flip { -1 } else { 1 }, if a.v_flip { -1 } else { 1 });
                    body = format!(r#"<g transform="translate({cx} {cy}) scale({sx} {sy}) translate({} {})">{body}</g>"#, -cx, -cy);
                }
                let turn = a.rotate.rem_euclid(4);
                if turn != 0 {
                    body = format!(r#"<g transform="rotate({} {cx} {cy})">{body}</g>"#, turn * 90);
                    if turn % 2 == 1 {
                        (vw, vh) = (vh, vw);
                        (vx, vy) = (cx - vw / 2.0, cy - vh / 2.0);
                    }
                }
            }
            Some(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{vw}" height="{vh}" viewBox="{vx} {vy} {vw} {vh}">{body}</svg>"#))
        };
        Ok(names.iter().filter_map(|n| svg(n).map(|s| (n.clone(), s.into_bytes()))).collect())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn pictures_of_a_set_become_svg_files() {
            let json = r#"{"prefix":"x","width":24,"height":20,"icons":{"a":{"body":"<path d=\"M0 0L10 0L10 5Z\"/>"},"b":{"body":"<path d=\"M0 0L4 0L4 4Z\"/>","width":32,"left":-2}},"aliases":{"c":{"parent":"a"},"d":{"parent":"c","rotate":1},"e":{"parent":"a","hFlip":true},"loop":{"parent":"loop"}},"not_found":["z"]}"#;
            let names: Vec<String> = ["a", "b", "c", "d", "e", "z", "loop"].iter().map(|s| s.to_string()).collect();
            let got = parse_set(json, &names).unwrap();
            assert_eq!(got.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["a", "b", "c", "d", "e"]);
            let svg = |i: usize| String::from_utf8(got[i].1.clone()).unwrap();
            assert!(svg(0).contains(r#"viewBox="0 0 24 20""#) && svg(1).contains(r#"viewBox="-2 0 32 20""#) && svg(2) == svg(0));
            assert!(svg(3).contains(r#"viewBox="2 -2 20 24""#) && svg(3).contains("rotate(90 12 10)") && svg(4).contains("scale(-1 1)"));
            for (_, s) in &got {
                let mut scene = crate::scene::Scene::default();
                assert!(super::super::normalize_svg(&String::from_utf8_lossy(s)).is_ok());
                assert_eq!(super::super::import_clip(s, &mut scene, 0, 10.0, crate::geom::Pt::new(0.0, 0.0)).unwrap().len(), 1);
            }
            assert!(parse_set("404", &names).is_err());
            assert_eq!(set_url("https://h", "x", &names[..2]), "https://h/x.json?icons=a,b");
        }
    }

    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        icons: Vec<String>,
        #[serde(default)]
        collections: HashMap<String, Coll>,
    }
    #[derive(Deserialize, Default)]
    struct Coll {
        #[serde(default)]
        name: String,
        #[serde(default)]
        author: Option<Auth>,
        #[serde(default)]
        license: Option<Lic>,
    }
    #[derive(Deserialize)]
    struct Auth {
        #[serde(default)]
        name: String,
    }
    #[derive(Deserialize)]
    struct Lic {
        #[serde(default)]
        title: String,
        #[serde(default)]
        spdx: String,
        #[serde(default)]
        url: String,
    }

    pub fn parse_search(json: &str) -> Result<Vec<Hit>, String> {
        let r: Reply = serde_json::from_str(json).map_err(|e| e.to_string())?;
        Ok(r
            .icons
            .iter()
            .filter_map(|full| {
                let (prefix, name) = full.split_once(':')?;
                let c = r.collections.get(prefix);
                Some(Hit {
                    prefix: prefix.to_string(),
                    name: name.to_string(),
                    set_name: c.map(|c| c.name.clone()).unwrap_or_default(),
                    license_title: c.and_then(|c| c.license.as_ref()).map(|l| l.title.clone()).unwrap_or_default(),
                    license_spdx: c.and_then(|c| c.license.as_ref()).map(|l| l.spdx.clone()).unwrap_or_default(),
                    license_url: c.and_then(|c| c.license.as_ref()).map(|l| l.url.clone()).unwrap_or_default(),
                    author: c.and_then(|c| c.author.as_ref()).map(|a| a.name.clone()).unwrap_or_default(),
                })
            })
            .collect())
    }
}

/// Put an SVG picture on the work area: all of it on `layer` (colours are ignored), scaled so the longer side is
/// `target_mm`, centred on `center`. Every line is an object of its own; several are a group. Returns the new shape ids.
pub fn import_clip(svg: &[u8], scene: &mut crate::scene::Scene, layer: usize, target_mm: f64, center: crate::geom::Pt) -> Result<Vec<u64>, String> {
    use crate::geom::Xf;
    let outlines = crate::svg::parse(svg)?;
    let ids: Vec<u64> = outlines.into_iter().flat_map(|o| o.contours).map(|c| scene.add(layer, crate::scene::Kind::Bezier(vec![c]), Xf::IDENTITY)).collect();
    if ids.is_empty() {
        return Err("the picture has no outlines".into());
    }
    let bounds = scene.bounds_of(&ids).ok_or("the picture is empty")?;
    let longest = bounds.width().max(bounds.height()).max(1e-9);
    let k = target_mm / longest;
    let c = bounds.center();
    // Scale about the picture's own centre, then move that centre to `center`.
    let xf = Xf::scale_about(k, k, c).then(Xf::translate(center.x - c.x, center.y - c.y));
    for id in &ids {
        if let Some(s) = scene.shape_mut(*id) {
            s.xf = s.xf.then(xf);
        }
    }
    if ids.len() > 1 {
        let g = scene.new_group_id();
        for id in &ids {
            if let Some(s) = scene.shape_mut(*id) {
                s.group = Some(g);
            }
        }
    }
    Ok(ids)
}

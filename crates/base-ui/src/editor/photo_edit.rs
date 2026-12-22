//! The photo editor: simple tools on the pixels of a picture that is on the page. A selection, a brush and an eraser, a clone stamp
//! and a fill of an area, all in greys only (the pictures of the programs are grey). The selection is cut or copied to the clipboard
//! of the system, crops the picture, and keeps the other tools inside it; a picture of the clipboard is pasted as a picture of its
//! own on the page. The scroll wheel zooms, the right or the middle button moves the picture, and the picture being edited does not
//! change until Apply.
use crate::units_ui::UnitAfter;
use super::image_ui::{column, PictureView};
use super::EditorHost;
use crate::i18n::tr;
use crate::theme;
use base_core::geom::Xf;
use base_core::scene::Kind;
use egui::{Color32, RichText, Sense, Stroke};

/// The width of the column with the tools.
const TOOLS_W: f32 = 250.0;
/// How much the steps of undo may take together, in bytes (a large picture keeps fewer of them).
const UNDO_BYTES: usize = 240_000_000;

/// The tools of the editor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PhotoTool {
    Select,
    Brush,
    Eraser,
    Clone,
    Fill,
}

impl PhotoTool {
    pub const ALL: [PhotoTool; 5] = [PhotoTool::Select, PhotoTool::Brush, PhotoTool::Eraser, PhotoTool::Clone, PhotoTool::Fill];

    pub fn label(self) -> &'static str {
        match self {
            PhotoTool::Select => "Select area",
            PhotoTool::Brush => "Brush",
            PhotoTool::Eraser => "Eraser",
            PhotoTool::Clone => "Clone",
            PhotoTool::Fill => "Fill",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            PhotoTool::Select => "square-dashed",
            PhotoTool::Brush => "brush",
            PhotoTool::Eraser => "eraser",
            PhotoTool::Clone => "stamp",
            PhotoTool::Fill => "paint-bucket",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            PhotoTool::Select => "Marks a part of the picture: drag over it. The other tools then paint only inside it; it can be cut, copied or cropped.",
            PhotoTool::Brush => "Paints with the grey that is chosen",
            PhotoTool::Eraser => "Paints white, as the material that is not touched",
            PhotoTool::Clone => "Copies one place of the picture to another: Ctrl+click (Cmd+click) where to copy from, then paint",
            PhotoTool::Fill => "Fills the area of similar greys around the point that is clicked",
        }
    }
}

/// The pixels being edited, the steps of undo and what one stroke needs. Separate from the window, so it can be tested.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// The greys as they are seen (a negative picture is turned back when it is applied).
    pub gray: Vec<u8>,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// The pixels as they were when the stroke began, and how much of each the stroke has covered so far (0..255): a stroke
    /// that passes a place twice does not make it darker, as with a real brush of that opacity.
    base: Vec<u8>,
    mask: Vec<u8>,
    in_stroke: bool,
    last: Option<(f32, f32)>,
    /// The part of the picture that changed since the texture was last made (x0, y0, x1, y1; the ends not included).
    pub dirty: Option<[usize; 4]>,
    /// The pixels as they were opened, to tell at the end whether anything changed (the steps of undo are not all kept).
    original: Vec<u8>,
    orig_w: usize,
    orig_h: usize,
    /// Where the pixels begin in the picture as it was opened (more than 0 after cropping).
    pub ox: usize,
    pub oy: usize,
    /// The selected part (x0, y0, x1, y1; the ends not included): the tools paint only inside it.
    pub sel: Option<[usize; 4]>,
    /// The size changed (cropped, or a crop undone): the texture is made again.
    pub resized: bool,
}

/// A step of undo: the pixels with their size and place.
struct Snap {
    w: usize,
    h: usize,
    ox: usize,
    oy: usize,
    gray: Vec<u8>,
}

/// What one dab puts down.
#[derive(Clone, Copy, Debug)]
pub enum Paint {
    /// A grey.
    Shade(u8),
    /// The pixels `(dx, dy)` away, as they were when the stroke began.
    Clone(f32, f32),
}

/// The brush: its diameter in pixels of the picture, how hard its edge is and how much it covers (both 0..1).
#[derive(Clone, Copy, Debug)]
pub struct Brush {
    pub size: f32,
    pub hardness: f32,
    pub opacity: f32,
}

impl Canvas {
    pub fn new(w: usize, h: usize, gray: Vec<u8>) -> Canvas {
        Canvas { w, h, original: gray.clone(), gray, undo: vec![], redo: vec![], base: vec![], mask: vec![], in_stroke: false, last: None, dirty: None, orig_w: w, orig_h: h, ox: 0, oy: 0, sel: None, resized: false }
    }

    fn snap(&self) -> Snap {
        Snap { w: self.w, h: self.h, ox: self.ox, oy: self.oy, gray: self.gray.clone() }
    }

    /// Go back to a step; the step that was there is given back.
    fn restore(&mut self, s: Snap) -> Snap {
        let now = Snap { w: self.w, h: self.h, ox: self.ox, oy: self.oy, gray: std::mem::replace(&mut self.gray, s.gray) };
        if (s.w, s.h) != (self.w, self.h) {
            self.resized = true;
            self.sel = None;
        }
        (self.w, self.h, self.ox, self.oy) = (s.w, s.h, s.ox, s.oy);
        self.dirty = Some([0, 0, self.w, self.h]);
        now
    }

    fn keep_undo(&mut self) {
        let max = (UNDO_BYTES / self.gray.len().max(1)).clamp(2, 50);
        let s = self.snap();
        self.undo.push(s);
        if self.undo.len() > max {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        self.end();
        if let Some(s) = self.undo.pop() {
            let now = self.restore(s);
            self.redo.push(now);
        }
    }

    pub fn redo(&mut self) {
        self.end();
        if let Some(s) = self.redo.pop() {
            let now = self.restore(s);
            self.undo.push(now);
        }
    }

    /// Are the pixels other than when they were opened?
    pub fn changed(&self) -> bool {
        (self.w, self.h) != (self.orig_w, self.orig_h) || self.gray != self.original
    }

    /// Where the tools may paint: the selection, or the whole picture.
    fn area(&self) -> [usize; 4] {
        self.sel.unwrap_or([0, 0, self.w, self.h])
    }

    /// Select the rectangle between two points (pixels of the picture); nothing when it has no area.
    pub fn select(&mut self, a: (f32, f32), b: (f32, f32)) {
        let edge = |v: f32, max: usize| (v.round().max(0.0) as usize).min(max);
        let (x0, x1) = (edge(a.0.min(b.0), self.w), edge(a.0.max(b.0), self.w));
        let (y0, y1) = (edge(a.1.min(b.1), self.h), edge(a.1.max(b.1), self.h));
        self.sel = (x1 > x0 && y1 > y0).then_some([x0, y0, x1, y1]);
    }

    pub fn select_all(&mut self) {
        self.sel = Some([0, 0, self.w, self.h]);
    }

    /// The selected pixels: their width, height and greys, and where they begin.
    pub fn selected(&self) -> Option<(usize, usize, Vec<u8>, usize, usize)> {
        let [x0, y0, x1, y1] = self.sel?;
        let gray = (y0..y1).flat_map(|y| self.gray[y * self.w + x0..y * self.w + x1].iter().copied()).collect();
        Some((x1 - x0, y1 - y0, gray, x0, y0))
    }

    /// Paint the selection with `shade` (white: the material is not touched there). False without a selection.
    pub fn clear_selected(&mut self, shade: u8) -> bool {
        let Some([x0, y0, x1, y1]) = self.sel else { return false };
        self.end();
        self.keep_undo();
        for y in y0..y1 {
            self.gray[y * self.w + x0..y * self.w + x1].fill(shade);
        }
        self.touch(x0, y0, x1, y1);
        true
    }

    /// Keep only the selection. False without one, or when it is the whole picture.
    pub fn crop(&mut self) -> bool {
        let Some([x0, y0, x1, y1]) = self.sel else { return false };
        if [x0, y0, x1, y1] == [0, 0, self.w, self.h] {
            return false;
        }
        self.end();
        let (_, _, gray, _, _) = self.selected().unwrap_or_default();
        self.keep_undo();
        self.gray = gray;
        (self.w, self.h) = (x1 - x0, y1 - y0);
        self.ox += x0;
        self.oy += y0;
        self.sel = None;
        self.resized = true;
        self.dirty = Some([0, 0, self.w, self.h]);
        true
    }

    fn touch(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        self.dirty = Some(match self.dirty {
            Some([a, b, c, d]) => [a.min(x0), b.min(y0), c.max(x1), d.max(y1)],
            None => [x0, y0, x1, y1],
        });
    }

    pub fn in_stroke(&self) -> bool {
        self.in_stroke
    }

    /// Begin a stroke at `(x, y)` (in pixels of the picture) with its first dab.
    pub fn begin(&mut self, x: f32, y: f32, paint: Paint, b: Brush) {
        self.keep_undo();
        self.base = self.gray.clone();
        self.mask = vec![0; self.gray.len()];
        self.in_stroke = true;
        self.last = Some((x, y));
        self.dab(x, y, paint, b);
    }

    /// Go on with the stroke to `(x, y)`: dabs close enough to make a line.
    pub fn to(&mut self, x: f32, y: f32, paint: Paint, b: Brush) {
        let Some((lx, ly)) = self.last else { return self.begin(x, y, paint, b) };
        let len = (x - lx).hypot(y - ly);
        let step = (b.size * 0.2).max(0.5);
        let n = (len / step).ceil() as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            self.dab(lx + (x - lx) * t, ly + (y - ly) * t, paint, b);
        }
        self.last = Some((x, y));
    }

    /// The end of the stroke.
    pub fn end(&mut self) {
        self.in_stroke = false;
        self.last = None;
        self.base = vec![];
        self.mask = vec![];
    }

    fn dab(&mut self, cx: f32, cy: f32, paint: Paint, b: Brush) {
        let r = (b.size / 2.0).max(0.5);
        // The full cover reaches `hard`, then it fades to nothing at `r`.
        let hard = r * b.hardness.clamp(0.0, 1.0);
        let [ax0, ay0, ax1, ay1] = self.area();
        let x0 = ((cx - r).floor().max(0.0) as usize).max(ax0);
        let y0 = ((cy - r).floor().max(0.0) as usize).max(ay0);
        let x1 = ((cx + r).ceil().max(0.0) as usize).min(ax1);
        let y1 = ((cy + r).ceil().max(0.0) as usize).min(ay1);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let cover = if d <= hard { 1.0 } else if d >= r { 0.0 } else { 1.0 - (d - hard) / (r - hard) };
                if cover <= 0.0 {
                    continue;
                }
                let i = y * self.w + x;
                let target = match paint {
                    Paint::Shade(g) => g,
                    Paint::Clone(dx, dy) => {
                        let (sx, sy) = ((x as f32 + dx).round(), (y as f32 + dy).round());
                        if sx < 0.0 || sy < 0.0 || sx as usize >= self.w || sy as usize >= self.h {
                            continue;
                        }
                        self.base[sy as usize * self.w + sx as usize]
                    }
                };
                let m = ((cover * 255.0) as u8).max(self.mask[i]);
                self.mask[i] = m;
                let k = m as f32 / 255.0 * b.opacity.clamp(0.0, 1.0);
                let from = self.base[i] as f32;
                self.gray[i] = (from + (target as f32 - from) * k).round() as u8;
            }
        }
        self.touch(x0, y0, x1, y1);
    }

    /// Fill the area of greys within `tolerance` of the one at `(x, y)` (joined side by side) with `shade`, covering `opacity` of it.
    pub fn fill(&mut self, x: usize, y: usize, shade: u8, tolerance: u8, opacity: f32) {
        let [ax0, ay0, ax1, ay1] = self.area();
        if x < ax0 || y < ay0 || x >= ax1 || y >= ay1 {
            return;
        }
        let seed = self.gray[y * self.w + x];
        let near = |g: u8| (g as i16 - seed as i16).unsigned_abs() <= tolerance as u16;
        let mut seen = vec![false; self.gray.len()];
        let mut todo = vec![(x, y)];
        let mut area = vec![];
        seen[y * self.w + x] = true;
        while let Some((px, py)) = todo.pop() {
            area.push(py * self.w + px);
            let mut look = |nx: usize, ny: usize| {
                let i = ny * self.w + nx;
                if !seen[i] && near(self.gray[i]) {
                    seen[i] = true;
                    todo.push((nx, ny));
                }
            };
            if px > ax0 {
                look(px - 1, py);
            }
            if px + 1 < ax1 {
                look(px + 1, py);
            }
            if py > ay0 {
                look(px, py - 1);
            }
            if py + 1 < ay1 {
                look(px, py + 1);
            }
        }
        self.keep_undo();
        let k = opacity.clamp(0.0, 1.0);
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for i in area {
            let g = self.gray[i] as f32;
            self.gray[i] = (g + (shade as f32 - g) * k).round() as u8;
            let (px, py) = (i % self.w, i / self.w);
            x0 = x0.min(px);
            y0 = y0.min(py);
            x1 = x1.max(px + 1);
            y1 = y1.max(py + 1);
        }
        self.touch(x0, y0, x1, y1);
    }
}

/// The commands of the selection and the clipboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipCmd {
    Cut,
    Copy,
    Paste,
    Crop,
    SelectAll,
    Deselect,
    /// White in the selection (Delete).
    Clear,
}

/// What was copied in the editor: its greys as they are seen and where it lay in the picture as it was opened, so that pasted it
/// lands where it was. `print`: the sum of the picture the clipboard of the system gave back, to know it is still there.
struct Copied {
    print: Option<u64>,
    w: usize,
    h: usize,
    gray: Vec<u8>,
    at: (usize, usize),
}

/// The window of the editor.
pub struct PhotoDlg {
    pub shape: u64,
    pub canvas: Canvas,
    /// Is the picture shown as its negative (its greys are turned back when it is applied)?
    invert: bool,
    pub tool: PhotoTool,
    pub shade: u8,
    pub brush: Brush,
    pub tolerance: u8,
    /// The place the clone stamp copies from (pixels), and how far it is from where the painting is, once the first stroke fixed it.
    pub clone_src: Option<(f32, f32)>,
    clone_offset: Option<(f32, f32)>,
    tex: Option<egui::TextureHandle>,
    /// How many pixels of the picture make one of the texture, along each side (more than one for a picture larger than the
    /// graphics card can show).
    tex_step: usize,
    view: PictureView,
    note: Option<&'static str>,
    /// Where the drag of the selection began (pixels).
    drag_from: Option<(f32, f32)>,
    copied: Option<Copied>,
    /// The last command of the clipboard and when: one key comes as a key and as a paste of the system, and is done once.
    last_clip: Option<(ClipCmd, std::time::Instant)>,
    /// A button of the column asked for this command.
    pending: Option<ClipCmd>,
}

impl PhotoDlg {
    pub fn new(shape: u64, im: &base_core::image::ImageData) -> PhotoDlg {
        let gray = if im.invert { im.gray.iter().map(|g| 255 - g).collect() } else { im.gray.clone() };
        let size = (im.px_w.max(im.px_h) as f32 / 40.0).clamp(4.0, 120.0).round();
        PhotoDlg {
            shape,
            canvas: Canvas::new(im.px_w as usize, im.px_h as usize, gray),
            invert: im.invert,
            tool: PhotoTool::Brush,
            shade: 0,
            brush: Brush { size, hardness: 0.6, opacity: 1.0 },
            tolerance: 24,
            clone_src: None,
            clone_offset: None,
            tex: None,
            tex_step: 1,
            view: PictureView::default(),
            note: None,
            drag_from: None,
            copied: None,
            last_clip: None,
            pending: None,
        }
    }

    /// The greys to store in the picture.
    pub fn result(&self) -> Vec<u8> {
        if self.invert {
            self.canvas.gray.iter().map(|g| 255 - g).collect()
        } else {
            self.canvas.gray.clone()
        }
    }

    /// The texture pixels `[tx0, tx1) × [ty0, ty1)`: each the mean of its `step` × `step` pixels of the picture.
    fn texels(c: &Canvas, step: usize, tx0: usize, ty0: usize, tx1: usize, ty1: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity((tx1 - tx0) * (ty1 - ty0));
        for ty in ty0..ty1 {
            for tx in tx0..tx1 {
                if step == 1 {
                    out.push(c.gray[ty * c.w + tx]);
                    continue;
                }
                let (x0, y0) = (tx * step, ty * step);
                let (x1, y1) = ((x0 + step).min(c.w), (y0 + step).min(c.h));
                let mut sum = 0u32;
                for y in y0..y1 {
                    for x in x0..x1 {
                        sum += c.gray[y * c.w + x] as u32;
                    }
                }
                out.push((sum / ((x1 - x0) * (y1 - y0)).max(1) as u32) as u8);
            }
        }
        out
    }

    /// Make the texture, or change the part of it that was painted.
    fn refresh(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.canvas.resized) {
            self.tex = None;
        }
        let c = &mut self.canvas;
        let dirty = c.dirty.take();
        let step = self.tex_step;
        let (tw, th) = (c.w.div_ceil(step), c.h.div_ceil(step));
        match (&mut self.tex, dirty) {
            (None, _) => {
                let side = ctx.input(|i| i.max_texture_side).max(1024);
                self.tex_step = c.w.max(c.h).div_ceil(side).max(1);
                let step = self.tex_step;
                let (tw, th) = (c.w.div_ceil(step), c.h.div_ceil(step));
                let img = egui::ColorImage::from_gray([tw, th], &Self::texels(c, step, 0, 0, tw, th));
                self.tex = Some(ctx.load_texture("photo-editor", img, egui::TextureOptions::LINEAR));
            }
            (Some(t), Some([x0, y0, x1, y1])) if x1 > x0 && y1 > y0 => {
                let (tx0, ty0, tx1, ty1) = (x0 / step, y0 / step, x1.div_ceil(step).min(tw), y1.div_ceil(step).min(th));
                let px = Self::texels(c, step, tx0, ty0, tx1, ty1);
                t.set_partial([tx0, ty0], egui::ColorImage::from_gray([tx1 - tx0, ty1 - ty0], &px), egui::TextureOptions::LINEAR);
            }
            _ => {}
        }
    }

    /// Undo (or redo) a step; the place the clone stamp copies from follows the pixels when the step was a crop.
    pub fn undo(&mut self, redo: bool) {
        let (ox, oy) = (self.canvas.ox as f32, self.canvas.oy as f32);
        if redo {
            self.canvas.redo();
        } else {
            self.canvas.undo();
        }
        let (dx, dy) = (self.canvas.ox as f32 - ox, self.canvas.oy as f32 - oy);
        self.clone_src = self.clone_src.map(|(x, y)| (x - dx, y - dy));
    }

    fn paint(&self) -> Option<Paint> {
        match self.tool {
            PhotoTool::Brush => Some(Paint::Shade(self.shade)),
            PhotoTool::Eraser => Some(Paint::Shade(255)),
            PhotoTool::Clone => self.clone_offset.map(|(dx, dy)| Paint::Clone(dx, dy)),
            PhotoTool::Fill | PhotoTool::Select => None,
        }
    }

    /// The pointer on the picture: painting with the left button, moving it with the right or the middle one, zooming with the wheel.
    fn input(&mut self, ui: &egui::Ui, resp: &egui::Response, rect: egui::Rect, pic: egui::Rect) {
        let k = pic.width() / self.canvas.w.max(1) as f32;
        let to_px = |p: egui::Pos2| ((p.x - pic.left()) / k, (p.y - pic.top()) / k);
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if let (Some(m), true) = (resp.hover_pos(), scroll != 0.0) {
                let z = (self.view.zoom * (scroll * 0.0025).exp()).clamp(1.0, 40.0);
                let f = z / self.view.zoom;
                self.view.pan = (m - rect.center()) * (1.0 - f) + self.view.pan * f;
                self.view.zoom = z;
            }
        }
        if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) {
            self.view.pan += resp.drag_delta();
        }
        let primary = ui.input(|i| i.pointer.primary_down());
        let pos = ui.input(|i| i.pointer.interact_pos());
        let command = ui.input(|i| i.modifiers.command || i.modifiers.alt);
        if self.tool == PhotoTool::Select {
            match (self.drag_from, primary, pos) {
                (Some(from), true, Some(p)) => self.canvas.select(from, to_px(p)),
                (Some(_), _, _) => self.drag_from = None,
                (None, true, Some(p)) if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) => {
                    // A new selection; a click without a drag leaves none.
                    self.drag_from = Some(to_px(p));
                    self.canvas.sel = None;
                    self.note = None;
                }
                _ => {}
            }
            return;
        }
        if self.tool == PhotoTool::Fill {
            if resp.clicked_by(egui::PointerButton::Primary) {
                if let Some(p) = pos {
                    let (x, y) = to_px(p);
                    if x >= 0.0 && y >= 0.0 {
                        self.canvas.fill(x as usize, y as usize, self.shade, self.tolerance, self.brush.opacity);
                    }
                }
            }
            return;
        }
        if self.canvas.in_stroke() {
            match (primary, pos) {
                (true, Some(p)) => {
                    let (x, y) = to_px(p);
                    if let Some(paint) = self.paint() {
                        self.canvas.to(x, y, paint, self.brush);
                    }
                }
                _ => self.canvas.end(),
            }
            return;
        }
        if primary && resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
            let Some(p) = pos else { return };
            let (x, y) = to_px(p);
            if self.tool == PhotoTool::Clone {
                if command {
                    self.clone_src = Some((x, y));
                    self.clone_offset = None;
                    self.note = None;
                    return;
                }
                match (self.clone_src, self.clone_offset) {
                    (None, _) => {
                        self.note = Some("First Ctrl+click (Cmd+click) where to copy from");
                        return;
                    }
                    // The first stroke after the place was chosen fixes how far it is; the next strokes keep that distance.
                    (Some((sx, sy)), None) => self.clone_offset = Some((sx - x, sy - y)),
                    _ => {}
                }
            }
            if let Some(paint) = self.paint() {
                self.canvas.begin(x, y, paint, self.brush);
            }
        }
    }
}

/// The 9 greys to pick from at once.
const SWATCHES: [u8; 9] = [0, 32, 64, 96, 128, 160, 192, 224, 255];

fn tools_column(ui: &mut egui::Ui, d: &mut PhotoDlg) {
    ui.label(RichText::new(tr("Tool")).strong());
    for t in PhotoTool::ALL {
        let on = d.tool == t;
        let ink = if on { Color32::WHITE } else { theme::text() };
        let mut b = egui::Button::image_and_text(crate::icons::slot(Some(t.icon()), ink), RichText::new(tr(t.label())).color(ink));
        if on {
            b = b.fill(theme::accent());
        }
        if ui.add_sized([ui.available_width(), 26.0], b).on_hover_text(tr(t.hint())).clicked() {
            d.tool = t;
            d.note = None;
        }
    }
    ui.add_space(8.0);
    selection_section(ui, d);
    if matches!(d.tool, PhotoTool::Brush | PhotoTool::Fill) {
        ui.label(RichText::new(tr("Grey")).strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
            for g in SWATCHES {
                let (r, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::click());
                ui.painter().rect_filled(r, 3.0, Color32::from_gray(g));
                let edge = if d.shade == g { Stroke::new(2.0, theme::accent()) } else { Stroke::new(1.0, theme::text_dim()) };
                ui.painter().rect_stroke(r, 3.0, edge, egui::StrokeKind::Inside);
                if resp.on_hover_text(format!("{}%", (100.0 - g as f32 / 2.55).round())).clicked() {
                    d.shade = g;
                }
            }
        });
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, Color32::from_gray(d.shade));
            ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, theme::text_dim()), egui::StrokeKind::Inside);
            // How dark: 0 % is white, 100 % black.
            let mut dark = 100.0 - d.shade as f32 / 2.55;
            if ui.add(egui::Slider::new(&mut dark, 0.0..=100.0).fixed_decimals(0).unit(" %")).on_hover_text(tr("How dark: 0 % is white, 100 % black")).changed() {
                d.shade = (255.0 - dark * 2.55).round().clamp(0.0, 255.0) as u8;
            }
        });
        ui.add_space(6.0);
    }
    if d.tool == PhotoTool::Select {
        // Nothing to set for the selection itself.
    } else if d.tool != PhotoTool::Fill {
        ui.label(tr("Size"));
        ui.add(egui::Slider::new(&mut d.brush.size, 1.0..=400.0).logarithmic(true).fixed_decimals(0).unit(" px"));
        ui.label(tr("Hardness"));
        let mut hard = d.brush.hardness * 100.0;
        if ui.add(egui::Slider::new(&mut hard, 0.0..=100.0).fixed_decimals(0).unit(" %")).changed() {
            d.brush.hardness = hard / 100.0;
        }
    } else {
        ui.label(tr("Tolerance"));
        ui.add(egui::Slider::new(&mut d.tolerance, 0..=128)).on_hover_text(tr("How different a grey may be and still be filled"));
    }
    if d.tool != PhotoTool::Select {
        ui.label(tr("Opacity"));
        let mut op = d.brush.opacity * 100.0;
        if ui.add(egui::Slider::new(&mut op, 1.0..=100.0).fixed_decimals(0).unit(" %")).changed() {
            d.brush.opacity = op / 100.0;
        }
    }
    if d.tool == PhotoTool::Clone {
        ui.add_space(6.0);
        let text = if d.clone_src.is_some() { tr("Ctrl+click (Cmd+click) chooses another place to copy from") } else { tr("First Ctrl+click (Cmd+click) where to copy from") };
        ui.label(RichText::new(text).small().color(theme::text_dim()));
    }
    if let Some(n) = d.note {
        ui.label(RichText::new(tr(n)).color(Color32::from_rgb(0xe0, 0x90, 0x30)));
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if ui.add_enabled(d.canvas.can_undo(), egui::Button::image_and_text(crate::icons::slot(Some("undo-2"), theme::text()), tr("Undo"))).clicked() {
            d.undo(false);
        }
        if ui.add_enabled(d.canvas.can_redo(), egui::Button::new(tr("Redo"))).clicked() {
            d.undo(true);
        }
    });
    ui.add_space(6.0);
    ui.label(RichText::new(tr("Scroll to zoom; drag with the right or the middle button to move the picture.")).small().color(theme::text_dim()));
}

/// The selection: its size, its commands and the paste of a new picture.
fn selection_section(ui: &mut egui::Ui, d: &mut PhotoDlg) {
    ui.label(RichText::new(tr("Selection")).strong());
    match d.canvas.sel {
        Some([x0, y0, x1, y1]) => {
            ui.label(format!("{} × {} px", x1 - x0, y1 - y0));
            if d.tool != PhotoTool::Select {
                ui.label(RichText::new(tr("The tools paint only inside the selection.")).small().color(theme::text_dim()));
            }
        }
        None => {
            ui.label(RichText::new(tr("Drag over the picture with Select area to mark a part of it.")).small().color(theme::text_dim()));
        }
    }
    let any = d.canvas.sel.is_some();
    let full = ui.available_width();
    let half = ((full - ui.spacing().item_spacing.x) / 2.0).max(40.0);
    let button = |ui: &mut egui::Ui, on: bool, icon: &str, label: &'static str, hint: &'static str, w: f32| {
        ui.add_enabled(on, egui::Button::image_and_text(crate::icons::slot(Some(icon), theme::text()), tr(label)).min_size(egui::vec2(w, 24.0))).on_hover_text(tr(hint)).clicked()
    };
    ui.horizontal(|ui| {
        if button(ui, any, "scissors", "Cut out", "Cuts the selected part to the clipboard and leaves white in its place.", half) {
            d.pending = Some(ClipCmd::Cut);
        }
        if button(ui, any, "copy", "Copy", "Copies the selected part to the clipboard.", half) {
            d.pending = Some(ClipCmd::Copy);
        }
    });
    if button(ui, true, "clipboard-paste", "Paste as a new picture", "Puts the picture of the clipboard on the page as a picture of its own; a part copied here lands where it was.", full) {
        d.pending = Some(ClipCmd::Paste);
    }
    if button(ui, any, "crop", "Crop to selection", "Keeps only the selected part; Apply changes the picture on the page.", full) {
        d.pending = Some(ClipCmd::Crop);
    }
    // One to a row: in some languages the two do not fit side by side.
    if ui.add(egui::Button::new(tr("Select all")).min_size(egui::vec2(full, 22.0))).clicked() {
        d.pending = Some(ClipCmd::SelectAll);
    }
    if ui.add_enabled(any, egui::Button::new(tr("Deselect")).min_size(egui::vec2(full, 22.0))).clicked() {
        d.pending = Some(ClipCmd::Deselect);
    }
    ui.add_space(8.0);
}

/// Copy the selection to the clipboard of the system. False without a selection.
fn copy<H: EditorHost + ?Sized>(h: &mut H, d: &mut PhotoDlg) -> bool {
    let Some((w, hh, gray, x0, y0)) = d.canvas.selected() else {
        d.note = Some("First select a part of the picture");
        return false;
    };
    let rgba = gray.iter().flat_map(|g| [*g, *g, *g, 255]).collect();
    h.set_clipboard_image(crate::clip_image::ClipImage { w: w as u32, h: hh as u32, rgba });
    // The sum of what the system gives back (it may store the picture a little otherwise than it was given).
    let print = h.clipboard_image().map(|c| c.fingerprint());
    d.copied = Some(Copied { print, w, h: hh, gray, at: (d.canvas.ox + x0, d.canvas.oy + y0) });
    d.note = Some("Copied to the clipboard");
    true
}

/// Put the picture of the clipboard on the page as a picture of its own, with as many millimetres to a pixel as the one being edited,
/// on its layer: a part copied in the editor where it lay, another picture at the corner of the one being edited.
fn paste_new<H: EditorHost + ?Sized>(h: &mut H, d: &mut PhotoDlg) {
    let Some(src) = h.scene().shape(d.shape).cloned() else { return };
    let Kind::Image(im) = &src.kind else { return };
    let (kx, ky) = (im.w / im.px_w.max(1) as f64, im.h / im.px_h.max(1) as f64);
    let clip = h.clipboard_image();
    let own = d.copied.as_ref().filter(|c| clip.as_ref().is_none_or(|i| Some(i.fingerprint()) == c.print));
    let (w, hh, seen, at) = match (own, clip) {
        (Some(c), _) => (c.w, c.h, c.gray.clone(), c.at),
        (None, Some(i)) => match base_core::image::ImageData::from_rgba(i.w, i.h, &i.rgba, "", 1.0) {
            Ok(x) => (x.px_w as usize, x.px_h as usize, x.gray, (0, 0)),
            Err(_) => {
                d.note = Some("The clipboard has no picture");
                return;
            }
        },
        (None, None) => {
            d.note = Some("The clipboard has no picture");
            return;
        }
    };
    // Kept as the picture keeps its greys, so the new one looks and works as the part it came from.
    let gray = if d.invert { seen.iter().map(|g| 255 - g).collect() } else { seen };
    let new = base_core::image::ImageData { name: tr("Pasted image").to_string(), px_w: w as u32, px_h: hh as u32, gray, w: w as f64 * kx, h: hh as f64 * ky, invert: d.invert };
    let xf = Xf::translate(at.0 as f64 * kx, at.1 as f64 * ky).then(src.xf);
    h.checkpoint();
    let id = h.scene_mut().add(src.layer, Kind::Image(new), xf);
    h.ed_mut().sel = vec![id];
    h.touch();
    d.note = Some("Pasted as a new picture on the page");
}

/// Carry out a command of the selection.
fn run_clip<H: EditorHost + ?Sized>(h: &mut H, d: &mut PhotoDlg, cmd: ClipCmd) {
    if matches!(cmd, ClipCmd::Cut | ClipCmd::Copy | ClipCmd::Paste) {
        if d.last_clip.is_some_and(|(c, t)| c == cmd && t.elapsed() < std::time::Duration::from_millis(400)) {
            return;
        }
        d.last_clip = Some((cmd, std::time::Instant::now()));
    }
    match cmd {
        ClipCmd::Copy => {
            copy(h, d);
        }
        ClipCmd::Cut => {
            if copy(h, d) {
                d.canvas.clear_selected(255);
                d.note = Some("Cut to the clipboard");
            }
        }
        ClipCmd::Clear => {
            if !d.canvas.clear_selected(255) {
                d.note = Some("First select a part of the picture");
            }
        }
        ClipCmd::Paste => paste_new(h, d),
        ClipCmd::Crop => {
            let (ox, oy) = (d.canvas.ox, d.canvas.oy);
            if d.canvas.crop() {
                // The place the clone stamp copies from moves with the pixels.
                let (dx, dy) = ((d.canvas.ox - ox) as f32, (d.canvas.oy - oy) as f32);
                d.clone_src = d.clone_src.map(|(x, y)| (x - dx, y - dy));
                d.note = None;
            } else {
                d.note = Some("First select a part of the picture");
            }
        }
        ClipCmd::SelectAll => d.canvas.select_all(),
        ClipCmd::Deselect => d.canvas.sel = None,
    }
}

/// A command of the selection from the menu or the keys of the program while the editor is open (true when it took it): Copy, Paste
/// and Select all reach the picture there instead of the drawing.
pub fn take_clip<H: EditorHost + ?Sized>(h: &mut H, cmd: ClipCmd) -> bool {
    let Some(mut d) = h.ed_mut().photo_dlg.take() else { return false };
    run_clip(h, &mut d, cmd);
    h.ed_mut().photo_dlg = Some(d);
    true
}

/// The keys without Ctrl or Cmd while the editor is open: Delete makes the selection white, Escape drops it; the other keys of the
/// drawing (the letters of the tools, the arrows) do nothing then.
pub fn keys<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    let plain = |k: egui::Key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k));
    if plain(egui::Key::Delete) || plain(egui::Key::Backspace) {
        take_clip(h, ClipCmd::Clear);
    }
    if plain(egui::Key::Escape) {
        take_clip(h, ClipCmd::Deselect);
    }
}

/// Undo (or redo, `redo`) in the editor while it is open: the keys and the menu of the program reach it there instead of the drawing
/// (true when it took them).
pub fn take_undo<H: EditorHost + ?Sized>(h: &mut H, redo: bool) -> bool {
    match h.ed_mut().photo_dlg.as_mut() {
        Some(d) => {
            if redo {
                d.undo(true);
            } else {
                d.undo(false);
            }
            true
        }
        None => false,
    }
}

/// Open the editor on the selected picture.
pub fn open<H: EditorHost + ?Sized>(h: &mut H) {
    let Some(id) = h.ed().sel.first().copied() else { return };
    if let Some(Kind::Image(im)) = h.scene().shape(id).map(|s| &s.kind) {
        let d = PhotoDlg::new(id, im);
        h.ed_mut().photo_dlg = Some(d);
    }
}

/// The window, while it is open.
pub fn window<H: EditorHost + ?Sized>(h: &mut H, ctx: &egui::Context) {
    let Some(mut d) = h.ed_mut().photo_dlg.take() else { return };
    if h.scene().shape(d.shape).is_none() {
        return;
    }
    // Cut, Copy and Paste of the system (Ctrl/Cmd+X, C, V); not while a field has the keyboard.
    if !ctx.egui_wants_keyboard_input() {
        let keys = ctx.input(|i| {
            i.events.iter().filter_map(|e| match e {
                egui::Event::Cut => Some(ClipCmd::Cut),
                egui::Event::Key { key: egui::Key::X, pressed: true, modifiers, .. } if modifiers.command => Some(ClipCmd::Cut),
                egui::Event::Copy => Some(ClipCmd::Copy),
                egui::Event::Paste(_) | egui::Event::PasteImage(_) => Some(ClipCmd::Paste),
                _ => None,
            })
            .collect::<Vec<_>>()
        });
        for k in keys {
            run_clip(h, &mut d, k);
        }
    }
    d.refresh(ctx);
    let mut open = true;
    let (mut accept, mut cancel) = (false, false);
    crate::window::popup(ctx, "w_photo_editor", &tr("Edit image"), [1060.0, 700.0], &mut open, |ui| {
        let page_h = crate::window::height_above(ui, "photo_dlg", crate::window::fill_size(ui).y);
        let gap = ui.spacing().item_spacing.x;
        let (page, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), page_h.max(160.0)), Sense::hover());
        let tools = egui::Rect::from_min_size(page.min, egui::vec2(TOOLS_W, page.height()));
        column(ui, tools, |ui| {
            egui::ScrollArea::vertical().id_salt("photo_tools").auto_shrink([false, false]).max_height(page.height()).show(ui, |ui| tools_column(ui, &mut d));
        });
        let rect = egui::Rect::from_min_max(egui::pos2(tools.right() + gap, page.top()), page.max);
        let resp = ui.interact(rect, ui.scope_id().with("photo_picture"), Sense::click_and_drag());
        let size = egui::vec2(d.canvas.w as f32, d.canvas.h as f32);
        let pic = d.view.place(rect, size);
        d.input(ui, &resp, rect, pic);
        let pic = d.view.place(rect, size);
        d.refresh(ui.ctx());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, Color32::from_gray(0x80));
        if let Some(t) = &d.tex {
            painter.image(t.id(), pic, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
        let k = pic.width() / d.canvas.w.max(1) as f32;
        // Where the clone stamp copies from: a cross, following the brush while it paints.
        if d.tool == PhotoTool::Clone {
            let at = match (d.clone_offset, resp.hover_pos()) {
                (Some((dx, dy)), Some(m)) => Some(m + egui::vec2(dx, dy) * k),
                _ => d.clone_src.map(|(x, y)| pic.min + egui::vec2(x, y) * k),
            };
            if let Some(c) = at {
                for (w, col) in [(3.0, Color32::BLACK), (1.5, Color32::WHITE)] {
                    painter.line_segment([c - egui::vec2(7.0, 0.0), c + egui::vec2(7.0, 0.0)], Stroke::new(w, col));
                    painter.line_segment([c - egui::vec2(0.0, 7.0), c + egui::vec2(0.0, 7.0)], Stroke::new(w, col));
                }
            }
        }
        // The selection: a dashed frame, black and white so it shows on every grey.
        if let Some([x0, y0, x1, y1]) = d.canvas.sel {
            let r = egui::Rect::from_min_max(pic.min + egui::vec2(x0 as f32, y0 as f32) * k, pic.min + egui::vec2(x1 as f32, y1 as f32) * k);
            let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            painter.add(egui::Shape::line(corners.to_vec(), Stroke::new(1.0, Color32::WHITE)));
            painter.extend(egui::Shape::dashed_line(&corners, Stroke::new(1.0, Color32::BLACK), 5.0, 5.0));
        }
        // The brush under the pointer: a circle of its size.
        if let (Some(m), true) = (resp.hover_pos(), !matches!(d.tool, PhotoTool::Fill | PhotoTool::Select)) {
            let r = (d.brush.size / 2.0 * k).max(1.5);
            painter.circle_stroke(m, r, Stroke::new(2.5, Color32::BLACK));
            painter.circle_stroke(m, r, Stroke::new(1.0, Color32::WHITE));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        } else if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        d.view.bar(ui, rect);
        if let Some(cmd) = d.pending.take() {
            run_clip(h, &mut d, cmd);
        }
        crate::window::footer(ui, "photo_dlg", |ui| {
            ui.horizontal(|ui| {
                accept = crate::widgets::apply_button(ui, &tr("Apply")).clicked();
                cancel = ui.button(tr("Cancel")).clicked();
            });
        });
    });
    if accept {
        if apply(h, &mut d) {
            ctx.request_repaint();
        }
        return;
    }
    if cancel || !open {
        return;
    }
    h.ed_mut().photo_dlg = Some(d);
}

/// Apply what was done to the picture on the page (true when it changed): its greys, and after a crop its size and place.
pub(crate) fn apply<H: EditorHost + ?Sized>(h: &mut H, d: &mut PhotoDlg) -> bool {
    d.canvas.end();
    if d.canvas.changed() {
        let gray = d.result();
        h.checkpoint();
        let c = &d.canvas;
        match h.scene_mut().unlocked_mut(d.shape) {
            Some(s) => {
                let mut shift = None;
                if let Kind::Image(im) = &mut s.kind {
                    // Cropped: as many millimetres to a pixel as before, and what is left stays where it was on the page.
                    if (c.w as u32, c.h as u32) != (im.px_w, im.px_h) {
                        let (kx, ky) = (im.w / im.px_w.max(1) as f64, im.h / im.px_h.max(1) as f64);
                        (im.px_w, im.px_h) = (c.w as u32, c.h as u32);
                        (im.w, im.h) = (c.w as f64 * kx, c.h as f64 * ky);
                        shift = Some(Xf::translate(c.ox as f64 * kx, c.oy as f64 * ky));
                    }
                    im.gray = gray;
                }
                if let Some(t) = shift {
                    s.xf = t.then(s.xf);
                }
            }
            None => h.say(tr("The picture is locked").to_string()),
        }
        h.ed_mut().image_tex.retain(|k, _| k.0 != d.shape);
        h.touch();
    }
    d.canvas.changed()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white(w: usize, h: usize) -> Canvas {
        Canvas::new(w, h, vec![255; w * h])
    }

    #[test]
    fn the_tools_paint_only_inside_the_selection() {
        let mut c = white(20, 20);
        c.select((5.0, 5.0), (10.0, 10.0));
        assert_eq!(c.sel, Some([5, 5, 10, 10]));
        c.begin(0.0, 7.0, Paint::Shade(0), Brush { size: 6.0, hardness: 1.0, opacity: 1.0 });
        c.to(19.0, 7.0, Paint::Shade(0), Brush { size: 6.0, hardness: 1.0, opacity: 1.0 });
        c.end();
        assert_eq!(c.gray[7 * 20 + 7], 0, "inside");
        assert_eq!(c.gray[7 * 20 + 2], 255, "left of it");
        assert_eq!(c.gray[7 * 20 + 15], 255, "right of it");
        // The fill too: the white around the selection stays white.
        let mut c = white(20, 20);
        c.select((2.0, 2.0), (4.0, 4.0));
        c.fill(3, 3, 0, 10, 1.0);
        assert_eq!(c.gray.iter().filter(|g| **g == 0).count(), 4);
        c.fill(10, 10, 0, 10, 1.0);
        assert_eq!(c.gray.iter().filter(|g| **g == 0).count(), 4, "a click outside the selection fills nothing");
    }

    #[test]
    fn a_drag_selects_and_a_click_drops_the_selection() {
        let mut c = white(20, 10);
        c.select((15.2, 8.0), (-3.0, 2.4));
        assert_eq!(c.sel, Some([0, 2, 15, 8]), "both ways, kept inside the picture");
        c.select((4.0, 4.0), (4.2, 4.1));
        assert_eq!(c.sel, None);
    }

    #[test]
    fn crop_keeps_the_selection_and_undo_brings_the_picture_back() {
        let gray: Vec<u8> = (0..6 * 4).map(|i| i as u8).collect();
        let mut c = Canvas::new(6, 4, gray.clone());
        c.select((1.0, 1.0), (4.0, 3.0));
        assert!(c.crop());
        assert_eq!((c.w, c.h, c.ox, c.oy, c.sel), (3, 2, 1, 1, None));
        assert_eq!(c.gray, vec![7, 8, 9, 13, 14, 15]);
        assert!(c.changed() && c.resized);
        // A crop of the crop counts from the first picture.
        c.select((1.0, 0.0), (3.0, 1.0));
        assert!(c.crop());
        assert_eq!((c.w, c.h, c.ox, c.oy), (2, 1, 2, 1));
        c.undo();
        c.undo();
        assert_eq!((c.w, c.h, c.ox, c.oy), (6, 4, 0, 0));
        assert_eq!(c.gray, gray);
        assert!(!c.changed());
        c.redo();
        assert_eq!(c.gray, vec![7, 8, 9, 13, 14, 15]);
        // The whole picture selected is no crop.
        c.select_all();
        assert!(!c.crop());
    }

    #[test]
    fn the_place_of_the_clone_stamp_follows_a_crop_and_its_undo() {
        let im = base_core::image::ImageData { name: "p".into(), px_w: 20, px_h: 20, gray: vec![255; 400], w: 20.0, h: 20.0, invert: false };
        let mut d = PhotoDlg::new(1, &im);
        d.clone_src = Some((12.0, 15.0));
        d.canvas.select((5.0, 6.0), (18.0, 19.0));
        let (ox, oy) = (d.canvas.ox, d.canvas.oy);
        assert!(d.canvas.crop());
        let (dx, dy) = ((d.canvas.ox - ox) as f32, (d.canvas.oy - oy) as f32);
        d.clone_src = d.clone_src.map(|(x, y)| (x - dx, y - dy));
        assert_eq!(d.clone_src, Some((7.0, 9.0)));
        d.undo(false);
        assert_eq!(d.clone_src, Some((12.0, 15.0)), "back where it was in the whole picture");
        d.undo(true);
        assert_eq!(d.clone_src, Some((7.0, 9.0)));
    }

    #[test]
    fn the_selection_is_cleared_to_white() {
        let mut c = Canvas::new(4, 4, vec![0; 16]);
        assert!(!c.clear_selected(255), "nothing selected");
        c.select((0.0, 0.0), (2.0, 4.0));
        assert!(c.clear_selected(255));
        assert_eq!(c.gray.iter().filter(|g| **g == 255).count(), 8);
        c.undo();
        assert!(c.gray.iter().all(|g| *g == 0));
    }

    /// A stroke paints its grey; going over the same place twice in one stroke does not make it darker than the opacity allows.
    #[test]
    fn a_stroke_paints_and_does_not_build_up() {
        let mut c = white(40, 40);
        let b = Brush { size: 8.0, hardness: 1.0, opacity: 0.5 };
        c.begin(10.0, 20.0, Paint::Shade(0), b);
        c.to(30.0, 20.0, Paint::Shade(0), b);
        c.to(10.0, 20.0, Paint::Shade(0), b);
        c.end();
        let g = c.gray[20 * 40 + 20];
        assert!((126..=129).contains(&g), "half of the way to black, {g}");
        assert_eq!(c.gray[2 * 40 + 20], 255, "far from the line nothing changed");
        assert!(c.changed());
        c.undo();
        assert!(c.gray.iter().all(|g| *g == 255), "undo takes the stroke back");
        assert!(!c.changed(), "nothing is left to apply");
        c.redo();
        assert_eq!(c.gray[20 * 40 + 20], g);
    }

    /// The fill takes the area joined to the point, within the tolerance, and stops at a darker line.
    #[test]
    fn the_fill_stops_at_a_line() {
        let mut c = white(20, 10);
        for y in 0..10 {
            c.gray[y * 20 + 10] = 0;
        }
        c.fill(2, 2, 100, 20, 1.0);
        assert_eq!(c.gray[5 * 20 + 3], 100);
        assert_eq!(c.gray[5 * 20 + 10], 0, "the line stays");
        assert_eq!(c.gray[5 * 20 + 15], 255, "beyond the line nothing is filled");
    }

    /// The clone stamp copies the pixels as they were when the stroke began.
    #[test]
    fn the_clone_stamp_copies_from_the_source() {
        let mut c = white(40, 20);
        for y in 0..20 {
            for x in 0..10 {
                c.gray[y * 40 + x] = 50;
            }
        }
        let b = Brush { size: 6.0, hardness: 1.0, opacity: 1.0 };
        // Copy from 25 pixels to the left.
        c.begin(30.0, 10.0, Paint::Clone(-25.0, 0.0), b);
        c.end();
        assert_eq!(c.gray[10 * 40 + 30], 50);
    }
}

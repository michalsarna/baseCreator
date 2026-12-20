//! The central area of a program divided into up to three panes, side by side or one above the other. Every pane has a bar of tabs
//! (no list to choose from): a tab is a drawing, the preview, the G-code of a project as text, the analysis of a G-code file or the
//! camera. A tab is dragged to another pane (or inside its bar to another place), or sent there from its menu (right click). The last
//! tab of a pane closed closes the pane. Nothing is opened twice: every tab is in one pane (or in a window of its own) only.
//!
//! A tab that is not a drawing comes back where it was when it is opened again: the preview closed in pane 2 opens in pane 2, also when
//! that pane went away with it ([`Home`]).
//!
//! One drawing is always the active one (it is what the tools, the menus and the keys work on); a drawing in another tab is shown
//! for looking only, with a zoom of its own, and a click makes it the active one.
//!
//! This module knows the layout and the tabs; what a tab shows and what closing it means is up to the program ([`PaneHost`]), as
//! with `EditorHost` and `TabHost`. With one pane (the default) the layout is the bar of tabs above the work area.
use crate::editor::View;
use crate::i18n::{tr, trf};
use crate::theme;
use egui::{Rect, Sense};
use serde::{Deserialize, Serialize};

/// The most panes at once.
pub const MAX_PANES: usize = 3;
/// The least size of a pane along the split, in points.
pub const MIN_PANE: f32 = 160.0;
const GAP: f32 = 6.0;

/// How the panes are placed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Default, Hash)]
pub enum Dir {
    /// Next to each other.
    #[default]
    Beside,
    /// One above the other.
    Stacked,
}

/// What a tab shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, Hash)]
pub enum Content {
    /// A drawing; the number is its recovery slot, which does not change while it is open.
    Doc(usize),
    /// The preview of the active drawing.
    Preview,
    /// The G-code of a project as text that can be edited; the number is the slot of the project.
    GcodeText(usize),
    /// The analysis of a G-code file.
    Gcode,
    Camera,
    /// A tab of the program's own (MillCreator's technical drawing is 0).
    Extra(u8),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pane {
    pub tabs: Vec<Content>,
    /// The tab that is shown.
    #[serde(default)]
    pub sel: usize,
    /// The share of the room; the shares are compared with each other.
    pub weight: f32,
    /// Which of the [`MAX_PANES`] places this is. The panes are in the order of their places, and a place is empty after its pane went
    /// away: a tab that comes back to it makes the pane again.
    #[serde(default)]
    pub place: usize,
    /// The zoom and the shift of the other drawing that is shown (not saved).
    #[serde(skip)]
    pub view: Option<View>,
}

impl Pane {
    pub fn new(tabs: Vec<Content>) -> Pane {
        Pane { tabs, sel: 0, weight: 1.0, place: 0, view: None }
    }

    /// The tab that is shown.
    pub fn shown(&self) -> Option<Content> {
        self.tabs.get(self.sel).copied()
    }
}

/// A tab taken out into a window of its own (on another monitor, for example). It stays until it is sent back or closed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Window {
    pub content: Content,
    /// Where the window was last seen (the top-left corner of its inside) and how big it was.
    pub pos: Option<[f32; 2]>,
    pub size: [f32; 2],
    #[serde(skip)]
    pub view: Option<View>,
    /// The position and size the window was made with. The builder of the window gets only these, every frame: a builder that follows
    /// the window makes egui send a move and a resize to the system when the two differ by a pixel, and the window shakes.
    #[serde(skip)]
    pub start: Option<(Option<[f32; 2]>, [f32; 2])>,
}

/// Where a tab that is not a drawing was last, to open it there again.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Home {
    /// Which tab ([`Content::kind`]).
    tab: Content,
    /// The place of its pane.
    place: usize,
    /// Its place in the bar.
    at: usize,
    /// It was in a window of its own: where that was and how big.
    #[serde(default)]
    window: Option<(Option<[f32; 2]>, [f32; 2])>,
}

impl Content {
    /// The tab a home is kept for; the G-code texts of all the projects have one. `None` for a drawing: it opens in the pane used last.
    fn kind(self) -> Option<Content> {
        match self {
            Content::Doc(_) => None,
            Content::GcodeText(_) => Some(Content::GcodeText(0)),
            c => Some(c),
        }
    }
}

/// The layout: what is where. Saved in the settings of the program.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Panes {
    pub dir: Dir,
    pub panes: Vec<Pane>,
    /// The tabs that live in windows of their own.
    #[serde(default)]
    pub windows: Vec<Window>,
    /// Where the tabs that are not drawings were last.
    #[serde(default)]
    homes: Vec<Home>,
    /// The share of the room ([`Pane::weight`]) every place had last, for a pane that comes back.
    #[serde(default = "equal_shares")]
    shares: [f32; MAX_PANES],
    /// The pane that was used last (a new drawing goes there, and a tab that was never open).
    #[serde(skip)]
    pub focus: usize,
    /// The active drawing the last time the layout looked, to show its tab when it changes.
    #[serde(skip)]
    seen_active: Option<usize>,
    /// The tab that was gone to last, until [`Panes::take_gone_to`].
    #[serde(skip)]
    gone_to: Option<Content>,
}

fn equal_shares() -> [f32; MAX_PANES] {
    [1.0; MAX_PANES]
}

impl Default for Panes {
    fn default() -> Panes {
        Panes { dir: Dir::Beside, panes: vec![Pane::new(vec![])], windows: vec![], homes: vec![], shares: equal_shares(), focus: 0, seen_active: None, gone_to: None }
    }
}

impl Panes {
    /// One pane only.
    pub fn is_single(&self) -> bool {
        self.panes.len() <= 1
    }

    /// Every tab in the panes, pane by pane.
    pub fn tabs(&self) -> Vec<Content> {
        self.panes.iter().flat_map(|p| p.tabs.iter().copied()).collect()
    }

    /// The tabs of each pane.
    pub fn layout(&self) -> Vec<Vec<Content>> {
        self.panes.iter().map(|p| p.tabs.clone()).collect()
    }

    /// Where a tab is: the pane and the place in its bar (a tab in a window is not in a pane).
    pub fn locate(&self, c: Content) -> Option<(usize, usize)> {
        self.panes.iter().enumerate().find_map(|(i, p)| p.tabs.iter().position(|t| *t == c).map(|j| (i, j)))
    }

    /// Is the tab open anywhere: in a pane or in a window?
    pub fn has(&self, c: Content) -> bool {
        self.locate(c).is_some() || self.windows.iter().any(|w| w.content == c)
    }

    /// Is a drawing in front of the pane used last (or no tab at all)? The preview, the G-code, the camera and the other tabs of the
    /// programs are only looked at: the tool palette and the arrange bar are greyed out while one of them is in front.
    pub fn drawing_in_front(&self) -> bool {
        let pane = self.panes.get(self.focus.min(self.panes.len().saturating_sub(1)));
        !matches!(pane.and_then(|p| p.shown()), Some(c) if !matches!(c, Content::Doc(_)))
    }

    /// The tab the person went to since the last call: it was clicked (also when it was in front of its pane already), or the person
    /// pressed in its pane or went to its window after another one. The preview is made again then.
    pub fn take_gone_to(&mut self) -> Option<Content> {
        self.gone_to.take()
    }

    /// The button of a tab that is open (*Preview…*, *Camera view*): the tab comes to the front when it is not there or when another
    /// pane or window is the one in use; `true` when it is the one in use: close it.
    pub fn close_or_raise(&mut self, ctx: &egui::Context, c: Content) -> bool {
        if self.windows.iter().any(|w| w.content == c) {
            return crate::window::close_or_raise(ctx, window_id(c));
        }
        // In a pane: in use when its tab is shown in the pane used last and no window was used since. A tab that is nowhere has
        // nothing to bring to the front.
        let shown = self.panes.get(self.focus).and_then(|p| p.shown()) == Some(c);
        !self.select(c) || (crate::window::main_window_in_front(ctx) && shown)
    }

    /// Show the tab (in its pane) and make its pane the one used last. `false` when the tab is not in a pane.
    pub fn select(&mut self, c: Content) -> bool {
        match self.locate(c) {
            Some((i, j)) => {
                if self.panes[i].sel != j {
                    self.panes[i].sel = j;
                    self.panes[i].view = None;
                }
                self.focus = i;
                true
            }
            None => false,
        }
    }

    /// Note where every tab is now and how big the panes are.
    fn remember(&mut self) {
        for p in &self.panes {
            if let Some(share) = self.shares.get_mut(p.place) {
                *share = p.weight;
            }
            for (at, kind) in p.tabs.iter().enumerate().filter_map(|(at, t)| Some((at, t.kind()?))) {
                self.homes.retain(|h| h.tab != kind);
                self.homes.push(Home { tab: kind, place: p.place, at, window: None });
            }
        }
        for w in &self.windows {
            let Some(kind) = w.content.kind() else { continue };
            let window = Some((w.pos, w.size));
            match self.homes.iter_mut().find(|h| h.tab == kind) {
                // The pane it was taken out of stays known.
                Some(h) => h.window = window,
                None => self.homes.push(Home { tab: kind, place: 0, at: usize::MAX, window }),
            }
        }
    }

    /// Put a tab into the pane it was in last, and show it; the pane is made again when it went away. A drawing and a tab that was
    /// never open go to the end of the pane used last.
    fn put(&mut self, c: Content) {
        let home = c.kind().and_then(|k| self.homes.iter().find(|h| h.tab == k)).filter(|h| h.place < MAX_PANES);
        let (i, at) = match home.map(|h| (h.place, h.at)) {
            None => (self.focus.min(self.panes.len() - 1), usize::MAX),
            Some((place, at)) => match self.panes.iter().position(|p| p.place == place) {
                Some(i) => (i, at),
                None => {
                    let i = self.panes.iter().filter(|p| p.place < place).count();
                    self.panes.insert(i, Pane { place, weight: self.shares[place], ..Pane::new(vec![]) });
                    (i, at)
                }
            },
        };
        let p = &mut self.panes[i];
        let at = at.min(p.tabs.len());
        p.tabs.insert(at, c);
        p.sel = at;
        p.view = None;
        self.focus = i;
    }

    /// The panes get the places 1, 2, 3 without a gap; the tabs that were in them keep to them.
    fn close_gaps(&mut self) {
        for (i, p) in self.panes.iter_mut().enumerate() {
            for h in self.homes.iter_mut().filter(|h| h.place == p.place) {
                h.place = i;
            }
            p.place = i;
        }
    }

    /// Panes without tabs go (the others close up); a layout always has a pane.
    fn drop_empty_panes(&mut self) {
        let mut focus = self.focus;
        let mut i = 0;
        self.panes.retain(|p| {
            let keep = !p.tabs.is_empty();
            if !keep && i < self.focus {
                focus = focus.saturating_sub(1);
            }
            i += 1;
            keep
        });
        if self.panes.is_empty() {
            self.panes.push(Pane::new(vec![]));
        }
        self.focus = focus.min(self.panes.len() - 1);
        for p in &mut self.panes {
            p.sel = p.sel.min(p.tabs.len().saturating_sub(1));
        }
        if self.panes.iter().any(|p| !(p.weight.is_finite() && p.weight > 0.0)) {
            self.equalize();
        }
    }

    fn take_from_panes(&mut self, c: Content) {
        for p in &mut self.panes {
            if let Some(j) = p.tabs.iter().position(|t| *t == c) {
                p.tabs.remove(j);
                if p.sel > j || p.sel >= p.tabs.len() {
                    p.sel = p.sel.saturating_sub(1);
                }
                p.view = None;
            }
        }
    }

    /// Take a tab away from the panes and the windows (it was closed). A pane that has no tab left goes away and the others close up.
    pub fn remove(&mut self, c: Content) {
        self.remember();
        self.take_from_panes(c);
        self.windows.retain(|w| w.content != c);
        self.drop_empty_panes();
    }

    /// Move a tab to the pane `to` (a number past the last pane makes a new one when there is room), at the place `at` of its bar (the
    /// end when `None`). The tab is shown there. `false` when it did not move.
    pub fn move_to(&mut self, c: Content, to: usize, at: Option<usize>) -> bool {
        let Some((from, j)) = self.locate(c) else { return false };
        if to >= self.panes.len() && (self.panes.len() >= MAX_PANES || self.panes[from].tabs.len() < 2) {
            // Three panes at most; a pane that holds only this tab cannot be split off from itself.
            return false;
        }
        if from == to {
            // Inside the bar: another place.
            let n = self.panes[from].tabs.len();
            let at = at.unwrap_or(n - 1).min(n - 1);
            let t = self.panes[from].tabs.remove(j);
            self.panes[from].tabs.insert(at, t);
            self.panes[from].sel = at;
            self.focus = from;
            return true;
        }
        self.take_from_panes(c);
        let target = if to >= self.panes.len() {
            // After the last pane, in the place of one that went away when there is such a place.
            if self.panes.last().is_some_and(|p| p.place + 1 >= MAX_PANES) {
                self.close_gaps();
            }
            let place = self.panes.last().map_or(0, |p| p.place + 1);
            self.panes.push(Pane { place, ..Pane::new(vec![]) });
            self.panes.len() - 1
        } else {
            to
        };
        let n = self.panes[target].tabs.len();
        let at = at.unwrap_or(n).min(n);
        self.panes[target].tabs.insert(at, c);
        self.panes[target].sel = at;
        self.panes[target].view = None;
        // The pane that gave the tab may be empty now: it goes, and the numbers shift.
        self.drop_empty_panes();
        self.equalize();
        if let Some((i, _)) = self.locate(c) {
            self.focus = i;
        }
        true
    }

    /// Put the view in two panes: the last tab of the first pane goes to a new pane. `false` when there is no room or the first pane has
    /// only one tab (nothing to put in the other pane).
    pub fn split_off_one(&mut self) -> bool {
        let Some(first) = self.panes.first() else { return false };
        if self.panes.len() >= MAX_PANES || first.tabs.len() < 2 {
            return false;
        }
        let last = first.tabs[first.tabs.len() - 1];
        self.move_to(last, self.panes.len(), None)
    }

    /// Put all the tabs in one pane again; the tabs that are closed forget their panes.
    pub fn merge_all(&mut self) {
        let all = self.tabs();
        let shown = self.panes.get(self.focus).and_then(|p| p.shown());
        self.panes = vec![Pane::new(all)];
        self.homes.clear();
        self.shares = equal_shares();
        self.focus = 0;
        if let Some(c) = shown {
            self.select(c);
        }
    }

    /// Take a tab out into a window of its own.
    pub fn pop_out(&mut self, c: Content) {
        if let Some((i, _)) = self.locate(c) {
            self.remember();
            let view = self.panes[i].view.take();
            self.take_from_panes(c);
            self.drop_empty_panes();
            self.windows.push(Window { content: c, pos: None, size: [640.0, 480.0], view, start: None });
        }
    }

    /// Bring the tab of window `i` back into the pane it was taken out of (or just close the window).
    pub fn window_back(&mut self, i: usize, as_tab: bool) {
        if i < self.windows.len() {
            let w = self.windows.remove(i);
            if as_tab {
                self.put(w.content);
            }
        }
    }

    /// Make the layout right after the world changed. `available` is every tab there is (open drawings, the preview, the camera…):
    /// a tab that is gone leaves, a new one comes where it was last (else into the pane used last) and is shown, twice the same tab is once, a pane without tabs
    /// goes. `active` is the slot of the active drawing: when it changed, its tab is shown.
    pub fn normalize(&mut self, available: &[Content], active: usize) {
        self.remember();
        let is_doc = |c: &Content| matches!(c, Content::Doc(_));
        let had_doc: Vec<bool> = self.panes.iter().map(|p| p.tabs.iter().any(is_doc)).collect();
        let mut seen: Vec<Content> = vec![];
        for p in &mut self.panes {
            let mut j = 0;
            let mut sel = p.sel;
            p.tabs.retain(|t| {
                let keep = available.contains(t) && !seen.contains(t);
                if keep {
                    seen.push(*t);
                } else if j < p.sel {
                    sel = sel.saturating_sub(1);
                }
                j += 1;
                keep
            });
            p.sel = sel;
        }
        self.windows.retain(|w| {
            let keep = available.contains(&w.content) && !seen.contains(&w.content);
            if keep {
                seen.push(w.content);
            }
            keep
        });
        if self.panes.is_empty() {
            self.panes.push(Pane::new(vec![]));
        }
        // The drawings of a saved layout are often others after a start: the new one comes into the pane the drawings had.
        if available.iter().any(|c| is_doc(c) && !seen.contains(c)) {
            if let Some(i) = self.panes.iter().zip(&had_doc).position(|(p, had)| *had && p.tabs.is_empty()) {
                self.focus = i;
            }
        }
        for c in available.iter().filter(|c| !seen.contains(c)) {
            let home = c.kind().and_then(|k| self.homes.iter().find(|h| h.tab == k));
            match home.and_then(|h| h.window) {
                Some((pos, size)) => self.windows.push(Window { content: *c, pos, size, view: None, start: None }),
                None => self.put(*c),
            }
        }
        self.drop_empty_panes();
        if self.seen_active != Some(active) {
            if self.seen_active.is_some() {
                self.select(Content::Doc(active));
            }
            self.seen_active = Some(active);
        }
    }

    pub fn equalize(&mut self) {
        for p in &mut self.panes {
            p.weight = 1.0;
        }
        self.shares = equal_shares();
    }

    /// The rectangles of the panes inside `area`, separated by gaps for the dividers; every pane is at least `min` wide (or
    /// high) when the area allows it.
    pub fn rects(&self, area: Rect, min: f32) -> Vec<Rect> {
        let n = self.panes.len();
        let along = if self.dir == Dir::Beside { area.width() } else { area.height() };
        let room = (along - GAP * (n.saturating_sub(1)) as f32).max(0.0);
        let total: f32 = self.panes.iter().map(|p| p.weight).sum::<f32>().max(1e-6);
        let min = min.min(room / n.max(1) as f32);
        let mut sizes: Vec<f32> = self.panes.iter().map(|p| room * p.weight / total).collect();
        // Raise the small ones to the minimum, taking it from the big ones.
        for _ in 0..n {
            let short: f32 = sizes.iter().map(|s| (min - s).max(0.0)).sum();
            if short <= 0.0 {
                break;
            }
            let big: f32 = sizes.iter().map(|s| (s - min).max(0.0)).sum();
            for s in &mut sizes {
                if *s < min {
                    *s = min;
                } else if big > 0.0 {
                    *s -= (*s - min) / big * short;
                }
            }
        }
        let mut pos = if self.dir == Dir::Beside { area.left() } else { area.top() };
        sizes
            .iter()
            .map(|s| {
                let r = if self.dir == Dir::Beside { Rect::from_min_max(egui::pos2(pos, area.top()), egui::pos2(pos + s, area.bottom())) } else { Rect::from_min_max(egui::pos2(area.left(), pos), egui::pos2(area.right(), pos + s)) };
                pos += s + GAP;
                r
            })
            .collect()
    }

    /// Move the divider after pane `i` by `delta` points inside `area`.
    pub fn drag(&mut self, i: usize, delta: f32, area: Rect, min: f32) {
        if i + 1 >= self.panes.len() {
            return;
        }
        let rects = self.rects(area, min);
        let size = |r: &Rect| if self.dir == Dir::Beside { r.width() } else { r.height() };
        let (a, b) = (size(&rects[i]), size(&rects[i + 1]));
        let min = min.min((a + b) / 2.0);
        let delta = delta.clamp(min - a, b - min);
        // The weights become the sizes, so that the other panes keep theirs; also the one of a pane that went away.
        let scale = rects.iter().map(size).sum::<f32>() / self.panes.iter().map(|p| p.weight).sum::<f32>().max(1e-6);
        for s in &mut self.shares {
            *s *= scale;
        }
        for (p, r) in self.panes.iter_mut().zip(&rects) {
            p.weight = size(r);
        }
        self.panes[i].weight = a + delta;
        self.panes[i + 1].weight = b - delta;
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The saved layout, or the single pane when there is none or it cannot be read.
    pub fn from_json(s: &str) -> Panes {
        let mut p = serde_json::from_str::<Panes>(s).ok().filter(|p| !p.panes.is_empty() && p.panes.len() <= MAX_PANES).unwrap_or_default();
        if p.panes.iter().any(|x| !(x.weight.is_finite() && x.weight > 0.0)) {
            p.equalize();
        }
        if p.shares.iter().any(|x| !(x.is_finite() && *x > 0.0)) {
            p.shares = equal_shares();
        }
        // A layout saved by an older version has no places.
        if p.panes.iter().any(|x| x.place >= MAX_PANES) || p.panes.windows(2).any(|w| w[0].place >= w[1].place) {
            for (i, x) in p.panes.iter_mut().enumerate() {
                x.place = i;
            }
        }
        p
    }
}

/// What the program does for the panes.
pub trait PaneHost {
    /// The title of a tab.
    fn tab_title(&self, content: Content) -> String;
    /// Has the tab unsaved work (it is marked with a dot)?
    fn tab_dirty(&self, _content: Content) -> bool {
        false
    }
    /// Draw what the tab shows. `view` is the zoom and the shift of the pane for a drawing that is not the active one.
    fn draw_pane(&mut self, ui: &mut egui::Ui, content: Content, view: &mut Option<View>) -> PaneEvent;
    /// The icon of the program, for the bar of a window of its own.
    fn window_logo(&self) -> Option<egui::TextureHandle> {
        None
    }
    /// Can this tab be taken out into a window of its own?
    fn can_pop_out(&self, _content: Content) -> bool {
        false
    }
    /// Is the project of this tab protected with a password (a padlock before its title)?
    fn tab_protected(&self, _content: Content) -> bool {
        false
    }
    /// Is the drawing of this tab opened with the open password (its menu offers to unlock it)?
    fn tab_locked(&self, _content: Content) -> bool {
        false
    }
    /// The item of the menu of a drawing's tab that opens the setup of its project (`None`: no such item).
    fn tab_setup_label(&self) -> Option<&'static str> {
        Some("Project setup…")
    }
}

/// What the menu of a drawing's tab asks for (the drawing is made the active one first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabCommand {
    /// File → Project information…
    Info,
    /// The setup of the project (Project setup…, Page setup…).
    Setup,
    /// Ask for the owner password of a drawing opened with the open password.
    Unlock,
}

/// What happened in the panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PaneEvent {
    #[default]
    Nothing,
    /// A drawing's tab (or the drawing shown for looking) was clicked: make it the active one.
    Activate(usize),
    /// The cross of a tab (or its menu): close it, asking about unsaved work first.
    Close(Content),
    /// The "+" of the pane `n`: a new drawing there.
    NewTab(usize),
    /// An item of the menu of the tab of the drawing in this slot.
    Menu(usize, TabCommand),
}

/// A tab that is being dragged.
#[derive(Clone, Copy, Debug)]
struct Drag(Content);

impl Panes {
    /// Draw the panes in the rest of `ui`: for each its bar of tabs and what the shown tab shows.
    pub fn show<H: PaneHost>(&mut self, h: &mut H, ui: &mut egui::Ui) -> PaneEvent {
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, Sense::hover());
        let rects = self.rects(area, MIN_PANE);
        let bar_h = crate::doc_tabs::tab_height() + 4.0;
        let mut event = PaneEvent::Nothing;
        let mut moves: Vec<(Content, usize, Option<usize>)> = vec![];
        let mut pops: Vec<Content> = vec![];
        let n_panes = self.panes.len();
        for i in 0..n_panes {
            let r = rects[i];
            let bar = Rect::from_min_size(r.min, egui::vec2(r.width(), bar_h));
            let body = Rect::from_min_max(egui::pos2(r.left(), r.top() + bar_h), r.max);
            ui.painter().rect_filled(bar, 0.0, theme::panel());
            // The bar: the tabs, then the "+".
            let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(egui::vec2(4.0, 2.0))).layout(egui::Layout::left_to_right(egui::Align::Max)));
            let mut rects_of_tabs: Vec<Rect> = vec![];
            let tabs = self.panes[i].tabs.clone();
            let sel = self.panes[i].sel;
            egui::ScrollArea::horizontal().id_salt(("pane_tabs", i)).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(&mut bui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (j, c) in tabs.iter().enumerate() {
                        let (resp, closed) = crate::doc_tabs::tab_widget_with(ui, &(i, c), &h.tab_title(*c), h.tab_dirty(*c), j == sel, Sense::click_and_drag(), h.tab_protected(*c).then_some("lock"));
                        rects_of_tabs.push(resp.rect);
                        resp.dnd_set_drag_payload(Drag(*c));
                        if closed || resp.middle_clicked() {
                            event = PaneEvent::Close(*c);
                        } else if resp.clicked() {
                            self.panes[i].sel = j;
                            self.panes[i].view = None;
                            self.focus = i;
                            self.gone_to = Some(*c);
                            if let Content::Doc(slot) = c {
                                event = PaneEvent::Activate(*slot);
                            }
                        }
                        resp.context_menu(|ui| {
                            // A drawing: its project information, its setup and, opened with the open password, the owner's way in.
                            if let Content::Doc(slot) = *c {
                                let mut item = |ui: &mut egui::Ui, text: &'static str, cmd| {
                                    if ui.button(tr(text)).clicked() {
                                        event = PaneEvent::Menu(slot, cmd);
                                        ui.close();
                                    }
                                };
                                item(ui, "Project information…", TabCommand::Info);
                                if let Some(label) = h.tab_setup_label() {
                                    item(ui, label, TabCommand::Setup);
                                }
                                if h.tab_locked(*c) {
                                    item(ui, "Unlock with the owner password…", TabCommand::Unlock);
                                }
                                ui.separator();
                            }
                            for target in 0..n_panes {
                                if target != i && ui.button(trf("Move to pane {}", &[&(target + 1)])).clicked() {
                                    moves.push((*c, target, None));
                                    ui.close();
                                }
                            }
                            // One more pane, when there is room and the pane has another tab to stay with.
                            if n_panes < MAX_PANES && tabs.len() > 1 && ui.button(trf("Move to pane {}", &[&(n_panes + 1)])).clicked() {
                                moves.push((*c, n_panes, None));
                                ui.close();
                            }
                            if h.can_pop_out(*c) {
                                ui.separator();
                                if ui.button(tr("Open in a separate window")).clicked() {
                                    pops.push(*c);
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button(tr("Close tab")).clicked() {
                                event = PaneEvent::Close(*c);
                                ui.close();
                            }
                        });
                    }
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(crate::doc_tabs::tab_height(), crate::doc_tabs::tab_height()), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(rect, 5.0, theme::panel_dark());
                    }
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "+", egui::FontId::proportional(18.0), theme::text());
                    if resp.on_hover_text(tr("New tab")).clicked() {
                        self.focus = i;
                        event = PaneEvent::NewTab(i);
                    }
                });
            });
            // Where a dragged tab lands: on this bar (at the place of the pointer) or on the body (at the end).
            let bar_zone = ui.interact(bar, ui.make_persistent_id(("pane_bar_zone", i)), Sense::hover());
            let body_zone = ui.interact(body, ui.make_persistent_id(("pane_body_zone", i)), Sense::hover());
            let at_pointer = |zone: &egui::Response| {
                let x = zone.ctx.pointer_latest_pos().map_or(f32::MAX, |p| p.x);
                rects_of_tabs.iter().filter(|t| t.center().x < x).count()
            };
            if bar_zone.dnd_hover_payload::<Drag>().is_some() {
                let k = at_pointer(&bar_zone);
                let x = if k < rects_of_tabs.len() { rects_of_tabs[k].left() - 1.0 } else { rects_of_tabs.last().map_or(bar.left() + 4.0, |t| t.right() + 1.0) };
                ui.painter().line_segment([egui::pos2(x, bar.top() + 3.0), egui::pos2(x, bar.bottom() - 1.0)], egui::Stroke::new(2.0, theme::accent()));
            }
            if let Some(d) = bar_zone.dnd_release_payload::<Drag>() {
                moves.push((d.0, i, Some(at_pointer(&bar_zone))));
            } else if let Some(d) = body_zone.dnd_release_payload::<Drag>() {
                moves.push((d.0, i, None));
            }
            if body_zone.dnd_hover_payload::<Drag>().is_some() {
                ui.painter().rect_stroke(body.shrink(1.0), 0.0, egui::Stroke::new(2.0, theme::accent()), egui::StrokeKind::Inside);
            }
            // A press in the body makes this pane the one used last (the tools are greyed out while a tab that is only looked at is
            // in front of it); not a press on a menu or a window that lies over it.
            let pressed_here = ui.input(|inp| inp.pointer.any_pressed().then(|| inp.pointer.interact_pos()).flatten()).is_some_and(|at| body.contains(at) && ui.ctx().layer_id_at(at).is_none_or(|l| l == ui.layer_id()));
            if pressed_here {
                if self.focus != i {
                    self.gone_to = self.panes[i].shown();
                }
                self.focus = i;
            }
            // The body: what the shown tab shows.
            let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(body));
            cui.set_clip_rect(body.intersect(ui.clip_rect()));
            let sel = self.panes[i].sel.min(self.panes[i].tabs.len().saturating_sub(1));
            if let Some(c) = self.panes[i].tabs.get(sel).copied() {
                let mut view = self.panes[i].view.take();
                let e = h.draw_pane(&mut cui, c, &mut view);
                self.panes[i].view = view;
                if e != PaneEvent::Nothing {
                    event = e;
                    self.focus = i;
                }
            }
        }
        // The dividers.
        let mut dragged = None;
        for i in 0..self.panes.len().saturating_sub(1) {
            let gap = if self.dir == Dir::Beside { Rect::from_min_max(egui::pos2(rects[i].right(), area.top()), egui::pos2(rects[i + 1].left(), area.bottom())) } else { Rect::from_min_max(egui::pos2(area.left(), rects[i].bottom()), egui::pos2(area.right(), rects[i + 1].top())) };
            let resp = ui.interact(gap, ui.make_persistent_id(("pane_divider", i)), Sense::click_and_drag());
            let colour = if resp.hovered() || resp.dragged() { theme::accent() } else { theme::border() };
            ui.painter().rect_filled(gap, 0.0, colour);
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(if self.dir == Dir::Beside { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
            }
            if resp.double_clicked() {
                self.equalize();
            } else if resp.dragged() {
                dragged = Some((i, if self.dir == Dir::Beside { resp.drag_delta().x } else { resp.drag_delta().y }));
            }
        }
        if let Some((i, d)) = dragged {
            self.drag(i, d, area, MIN_PANE);
        }
        for (c, to, at) in moves {
            self.move_to(c, to, at);
        }
        for c in pops {
            self.pop_out(c);
        }
        event
    }
}

/// The window of its own of a tab that was taken out.
fn window_id(c: Content) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(("work_pane_window", c))
}

impl Panes {
    /// Draw the windows of the tabs that were taken out (call it every frame, outside the panels). Closing a window, or its "Back to
    /// the main window" button, puts the tab back. Remembers where the window is.
    pub fn show_windows<H: PaneHost>(&mut self, h: &mut H, ctx: &egui::Context) -> PaneEvent {
        let mut event = PaneEvent::Nothing;
        let mut back: Option<usize> = None;
        for i in 0..self.windows.len() {
            let content = self.windows[i].content;
            let now = (self.windows[i].pos, self.windows[i].size);
            let (start_pos, start_size) = *self.windows[i].start.get_or_insert(now);
            let title = h.tab_title(content);
            let logo = h.window_logo();
            let mut builder = crate::window::own_window_builder(&title).with_inner_size(start_size).with_min_inner_size([320.0, 240.0]);
            if let Some(p) = start_pos {
                builder = builder.with_position(p);
            }
            let mut view = self.windows[i].view.take();
            let mut seen: Option<([f32; 2], [f32; 2])> = None;
            let id = window_id(content);
            let in_use = crate::window::in_use(ctx, id);
            ctx.show_viewport_immediate(id, builder, |ctx, _class| {
                // The same bar, edges and square corners as the main window.
                if crate::window::own_window(ctx, &title, logo.as_ref(), egui::vec2(320.0, 240.0)) {
                    back = Some(i);
                }
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(tr("Back to the main window")).clicked() {
                            back = Some(i);
                        }
                    });
                    ui.separator();
                    let e = h.draw_pane(ui, content, &mut view);
                    if e != PaneEvent::Nothing {
                        event = e;
                    }
                });
                if ctx.input(|i| i.viewport().close_requested()) {
                    back = Some(i);
                }
                // The position is the one of the outer frame: the builder's position is the outer one, and the inner one (below the
                // title bar) sent back every frame moved the window down by the height of the title bar until it hit the bottom.
                let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
                if let (Some(o), Some(r)) = (outer.or(inner), inner) {
                    seen = Some(([o.min.x, o.min.y], [r.width(), r.height()]));
                }
            });
            self.windows[i].view = view;
            if !in_use && crate::window::in_use(ctx, id) {
                self.gone_to = Some(content);
            }
            if let Some((pos, size)) = seen {
                self.windows[i].pos = Some(pos);
                self.windows[i].size = size;
            }
        }
        if let Some(i) = back {
            self.window_back(i, true);
        }
        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Content::*;

    fn area() -> Rect {
        Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(906.0, 400.0))
    }

    fn with(tabs: &[Content]) -> Panes {
        let mut p = Panes::default();
        p.normalize(tabs, 0);
        p
    }

    #[test]
    fn new_tabs_come_into_the_pane_used_last_and_are_shown_and_gone_ones_leave() {
        let mut p = with(&[Doc(0), Preview]);
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview]]);
        assert_eq!(p.panes[0].shown(), Some(Preview), "the tab that came last is shown");
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!(p.panes[0].shown(), Some(Camera));
        // The preview is closed: it leaves and a neighbour is shown.
        p.normalize(&[Doc(0), Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Camera]]);
        assert_eq!(p.panes[0].shown(), Some(Camera));
        // Nothing is twice.
        p.panes[0].tabs.push(Doc(0));
        p.normalize(&[Doc(0), Camera], 0);
        assert_eq!(p.tabs(), vec![Doc(0), Camera]);
    }

    #[test]
    fn the_button_of_a_tab_brings_it_to_the_front_and_closes_it_only_from_there() {
        let ctx = egui::Context::default();
        let mut p = with(&[Doc(0), Preview, Camera]);
        assert_eq!(p.panes[0].shown(), Some(Camera));
        assert!(!p.close_or_raise(&ctx, Preview), "it was behind the camera");
        assert_eq!(p.panes[0].shown(), Some(Preview));
        assert!(p.close_or_raise(&ctx, Preview), "now it is in front: close it");
        // Shown in another pane while the drawing is in use: the first click goes to its pane, the second closes it.
        p.move_to(Preview, 1, None);
        p.select(Doc(0));
        assert!(!p.close_or_raise(&ctx, Preview));
        assert_eq!(p.focus, 1);
        assert!(p.close_or_raise(&ctx, Preview));
        // In a window of its own: the same.
        p.pop_out(Preview);
        assert!(!p.close_or_raise(&ctx, Preview));
        assert!(p.close_or_raise(&ctx, Preview));
        // The button pressed in the main window still knows that the window was in front, also when the press and the release come in one
        // frame (a tap); once the window is drawn no more it is forgotten.
        let click = |down| egui::Event::PointerButton { pos: egui::pos2(5.0, 5.0), button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
        for frames in [vec![vec![click(true), click(false)]], vec![vec![click(true)], vec![click(false)]]] {
            for (again, close) in [(false, true), (true, false)] {
                if !again {
                    p.close_or_raise(&ctx, Preview);
                }
                let mut got = None;
                for events in frames.clone() {
                    let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                        crate::window::window_edges(ui.ctx());
                        if ui.input(|i| i.pointer.any_released()) {
                            got = Some(p.close_or_raise(ui.ctx(), Preview));
                        }
                    });
                    out.textures_delta.clear();
                }
                assert_eq!(got, Some(close));
            }
        }
        // A tab in a pane is not in front while a window is the one used last.
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| crate::window::window_edges(ui.ctx()));
        out.textures_delta.clear();
        p.windows.clear();
        p.panes[0].tabs.push(Preview);
        p.select(Preview);
        assert!(!p.close_or_raise(&ctx, Preview), "the window was used last");
        assert!(p.close_or_raise(&ctx, Preview));
    }

    #[test]
    fn a_tab_goes_to_another_pane_and_the_last_tab_of_a_pane_closes_the_pane() {
        let mut p = with(&[Doc(0), Doc(1), Preview]);
        assert!(p.move_to(Preview, 1, None));
        assert_eq!(p.layout(), vec![vec![Doc(0), Doc(1)], vec![Preview]]);
        assert_eq!(p.focus, 1);
        // The other pane has one tab only: it cannot be split further from itself, but it can go to the first pane.
        assert!(!p.move_to(Preview, 2, None), "a pane that holds only this tab does not make another");
        assert!(p.move_to(Preview, 0, Some(1)));
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview, Doc(1)]], "the pane that was left empty is gone");
        // A third pane, and no fourth.
        assert!(p.move_to(Doc(1), 1, None) && p.move_to(Preview, 2, None));
        assert_eq!(p.layout().len(), 3);
        p.panes[0].tabs.push(Camera);
        assert!(!p.move_to(Camera, 3, None), "three panes at most");
        // Closing the last tab of a pane closes the pane and the others close up.
        p.remove(Doc(1));
        assert_eq!(p.layout(), vec![vec![Doc(0), Camera], vec![Preview]]);
    }

    #[test]
    fn a_tab_is_dragged_to_a_place_inside_its_bar() {
        let mut p = with(&[Doc(0), Doc(1), Preview]);
        assert!(p.move_to(Doc(0), 0, Some(2)));
        assert_eq!(p.layout(), vec![vec![Doc(1), Preview, Doc(0)]]);
        assert_eq!(p.panes[0].shown(), Some(Doc(0)));
        assert!(p.move_to(Doc(0), 0, Some(0)));
        assert_eq!(p.layout()[0][0], Doc(0));
    }

    #[test]
    fn the_view_is_split_in_two_and_put_together_again() {
        let mut p = with(&[Doc(0)]);
        assert!(!p.split_off_one(), "one tab: nothing to put in the other pane");
        let mut p = with(&[Doc(0), Preview]);
        assert!(p.split_off_one());
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Preview]]);
        p.merge_all();
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview]]);
    }

    #[test]
    fn the_tab_of_the_drawing_that_became_active_is_shown() {
        let mut p = with(&[Doc(0), Doc(1), Preview]);
        p.normalize(&[Doc(0), Doc(1), Preview], 0);
        assert_eq!(p.panes[0].shown(), Some(Preview), "the preview was shown last");
        p.normalize(&[Doc(0), Doc(1), Preview], 1);
        assert_eq!(p.panes[0].shown(), Some(Doc(1)), "the active drawing changed: its tab is shown");
        p.move_to(Doc(0), 1, None);
        p.normalize(&[Doc(0), Doc(1), Preview], 0);
        assert_eq!(p.panes[1].shown(), Some(Doc(0)));
        assert_eq!(p.focus, 1);
    }

    #[test]
    fn a_divider_moves_two_panes_and_keeps_the_least_size() {
        let mut p = with(&[Doc(0), Preview]);
        p.split_off_one();
        p.drag(0, 100.0, area(), MIN_PANE);
        let r = p.rects(area(), MIN_PANE);
        assert!((r[0].width() - 550.0).abs() < 0.5, "{r:?}");
        p.drag(0, 5000.0, area(), MIN_PANE);
        let r = p.rects(area(), MIN_PANE);
        assert!((r[1].width() - MIN_PANE).abs() < 0.5 && (r[0].width() + r[1].width() + GAP - 906.0).abs() < 0.5);
        p.equalize();
        assert!(p.panes.iter().all(|x| x.weight == 1.0));
        p.dir = Dir::Stacked;
        let r = p.rects(area(), 10.0);
        assert!(r.iter().all(|r| r.width() == 906.0));
    }

    #[test]
    fn the_layout_is_saved_and_read_back_and_nonsense_gives_one_pane() {
        let mut p = with(&[Doc(0), Doc(1), Preview]);
        p.dir = Dir::Stacked;
        p.move_to(Preview, 1, None);
        p.drag(0, 40.0, area(), MIN_PANE);
        let q = Panes::from_json(&p.to_json());
        assert_eq!(q.dir, Dir::Stacked);
        assert_eq!(q.layout(), p.layout());
        assert!((q.panes[0].weight - p.panes[0].weight).abs() < 1e-3);
        assert!(Panes::from_json("").is_single() && Panes::from_json("{\"dir\":1}").is_single() && Panes::from_json("{\"dir\":\"Beside\",\"panes\":[]}").is_single());
        // A saved layout that names a drawing that is not open any more is mended when it meets the real tabs.
        let mut q = Panes::from_json(&p.to_json());
        q.normalize(&[Doc(1), Preview], 1);
        assert!(!q.has(Doc(0)));
        assert!(q.has(Doc(1)) && q.has(Preview));
    }

    #[test]
    fn a_tab_goes_out_into_a_window_and_comes_back() {
        let mut p = with(&[Doc(0), Preview, Camera]);
        p.pop_out(Preview);
        assert_eq!(p.layout(), vec![vec![Doc(0), Camera]]);
        assert!(p.has(Preview));
        // It is not put into a pane again while it lives in a window.
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Camera]]);
        p.window_back(0, true);
        assert!(p.locate(Preview).is_some() && p.windows.is_empty());
        p.pop_out(Camera);
        p.normalize(&[Doc(0), Preview], 0);
        assert!(p.windows.is_empty(), "a window of a tab that is gone goes too");
        let q = Panes::from_json(&Panes { windows: vec![Window { content: Preview, pos: Some([2000.0, 100.0]), size: [640.0, 480.0], view: None, start: None }], ..Panes::default() }.to_json());
        assert_eq!(q.windows[0].pos, Some([2000.0, 100.0]));
    }

    #[test]
    fn a_tab_opened_again_comes_back_to_its_pane_also_when_the_pane_went_with_it() {
        let all = [Doc(0), Doc(1), Preview, Camera];
        let mut p = with(&all);
        p.move_to(Camera, 1, None);
        p.drag(0, 150.0, area(), MIN_PANE);
        let widths = |p: &Panes| p.rects(area(), MIN_PANE).iter().map(|r| r.width().round()).collect::<Vec<_>>();
        let before = widths(&p);
        // Closed: its pane goes. Opened again, also after the program was started anew: pane 2, as wide as it was.
        p.normalize(&[Doc(0), Doc(1), Preview], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Doc(1), Preview]]);
        for mut q in [p.clone(), Panes::from_json(&p.to_json())] {
            q.normalize(&all, 0);
            assert_eq!(q.layout(), vec![vec![Doc(0), Doc(1), Preview], vec![Camera]]);
            assert_eq!((widths(&q), q.focus), (before.clone(), 1));
        }
        // In the same pane: the same place in the bar, and it is shown.
        p.normalize(&all, 0);
        p.move_to(Preview, 0, Some(1));
        p.normalize(&[Doc(0), Doc(1), Camera], 0);
        p.select(Camera);
        p.normalize(&all, 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview, Doc(1)], vec![Camera]]);
        assert_eq!((p.panes[0].shown(), p.focus), (Some(Preview), 0));
    }

    #[test]
    fn the_panes_come_back_in_their_order_whichever_is_opened_first() {
        let text = GcodeText(0);
        for first in [Preview, text] {
            let mut p = with(&[Doc(0), Preview, text]);
            p.move_to(Preview, 1, None);
            p.move_to(text, 2, None);
            p.drag(1, 90.0, area(), MIN_PANE);
            let weights = |p: &Panes| p.panes.iter().map(|x| x.weight.round()).collect::<Vec<_>>();
            let before = weights(&p);
            p.normalize(&[Doc(0), text], 0);
            p.normalize(&[Doc(0)], 0);
            p.normalize(&[Doc(0), first], 0);
            assert_eq!(p.layout(), vec![vec![Doc(0)], vec![first]]);
            p.normalize(&[Doc(0), Preview, text], 0);
            assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Preview], vec![text]]);
            assert_eq!(weights(&p), before);
            // The G-code of another project opens where the one before was.
            p.normalize(&[Doc(0), Preview], 0);
            p.normalize(&[Doc(0), Preview, GcodeText(3)], 0);
            assert_eq!(p.layout()[2], [GcodeText(3)]);
        }
    }

    #[test]
    fn a_tab_comes_back_to_pane_two_when_another_tab_is_there_now() {
        let mut p = with(&[Doc(0), Camera]);
        p.split_off_one();
        p.normalize(&[Doc(0)], 0);
        p.normalize(&[Doc(0), Preview], 0);
        assert_eq!(p.layout().len(), 1, "a tab that was never open comes into the pane used last");
        p.move_to(Preview, 1, None);
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Camera, Preview]]);
        // Moved by hand: from then on the new pane is its own.
        p.move_to(Camera, 0, None);
        p.normalize(&[Doc(0), Preview], 0);
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Camera], vec![Preview]]);
        // One pane asked for: the closed ones do not split it again.
        p.move_to(Camera, 1, None);
        p.normalize(&[Doc(0), Preview], 0);
        p.merge_all();
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview, Camera]]);
    }

    #[test]
    fn a_new_pane_takes_a_free_place_and_never_a_fourth() {
        // Panes 1 and 3 are there, 2 went away: a new pane after the last one closes the gap.
        let mut p = with(&[Doc(0), Preview, Camera]);
        p.move_to(Preview, 1, None);
        p.move_to(Camera, 1, None);
        p.move_to(Camera, 2, None);
        p.normalize(&[Doc(0), Camera, Gcode], 0);
        p.move_to(Gcode, 2, None);
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Camera], vec![Gcode]]);
        assert_eq!(p.panes.iter().map(|x| x.place).collect::<Vec<_>>(), [0, 1, 2]);
        p.normalize(&[Doc(0), Preview, Camera, Gcode], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Preview, Camera], vec![Gcode]]);
    }

    #[test]
    fn a_tab_closed_in_its_window_opens_in_a_window_and_goes_back_to_the_pane_it_came_from() {
        let mut p = with(&[Doc(0), Preview, Camera]);
        p.move_to(Camera, 1, None);
        p.pop_out(Camera);
        p.windows[0].pos = Some([50.0, 60.0]);
        p.windows[0].size = [700.0, 500.0];
        p.normalize(&[Doc(0), Preview], 0);
        assert!(p.windows.is_empty());
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert_eq!((p.windows[0].content, p.windows[0].pos, p.windows[0].size), (Camera, Some([50.0, 60.0]), [700.0, 500.0]));
        p.window_back(0, true);
        assert_eq!(p.layout(), vec![vec![Doc(0), Preview], vec![Camera]]);
        p.normalize(&[Doc(0), Preview], 0);
        p.normalize(&[Doc(0), Preview, Camera], 0);
        assert!(p.windows.is_empty() && p.layout()[1] == [Camera], "the last time it was in the pane");
    }

    #[test]
    fn a_layout_of_an_older_version_gets_its_places() {
        let old = r#"{"dir":"Beside","panes":[{"tabs":[{"Doc":0}],"sel":0,"weight":2.0},{"tabs":["Camera"],"sel":0,"weight":1.0}]}"#;
        let mut p = Panes::from_json(old);
        assert_eq!(p.panes.iter().map(|x| x.place).collect::<Vec<_>>(), [0, 1]);
        // The camera is not open at the start: its pane goes, and comes back with it.
        p.normalize(&[Doc(0)], 0);
        p.normalize(&[Doc(0), Camera], 0);
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Camera]]);
        assert_eq!(p.panes.iter().map(|x| x.weight).collect::<Vec<_>>(), [2.0, 1.0]);
        // The camera on the left, and another drawing than the last time.
        let mut p = Panes::from_json(r#"{"dir":"Beside","panes":[{"tabs":["Camera"],"weight":1.0},{"tabs":[{"Doc":3}],"weight":1.0}]}"#);
        p.normalize(&[Doc(0)], 0);
        p.normalize(&[Doc(0), Camera], 0);
        assert_eq!(p.layout(), vec![vec![Camera], vec![Doc(0)]]);
    }

    struct Host {
        drew: Vec<Content>,
        click: Option<usize>,
    }

    impl PaneHost for Host {
        fn tab_title(&self, c: Content) -> String {
            format!("{c:?}")
        }
        fn draw_pane(&mut self, ui: &mut egui::Ui, content: Content, _view: &mut Option<View>) -> PaneEvent {
            self.drew.push(content);
            ui.label("x");
            self.click.take().map(PaneEvent::Activate).unwrap_or_default()
        }
    }

    #[test]
    fn every_pane_draws_its_shown_tab_once_and_a_click_on_a_drawing_is_reported() {
        let ctx = egui::Context::default();
        let mut h = Host { drew: vec![], click: None };
        let mut p = with(&[Doc(0), Preview, Camera]);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            p.show(&mut h, ui);
        })
        .textures_delta
        .clear();
        assert_eq!(h.drew, [Camera], "one pane: the tab that is shown");
        p.move_to(Preview, 1, None);
        p.move_to(Doc(0), 2, None);
        h.drew.clear();
        h.click = Some(0);
        let mut got = PaneEvent::Nothing;
        ctx.run_ui(egui::RawInput::default(), |ui| {
            got = p.show(&mut h, ui);
        })
        .textures_delta
        .clear();
        assert_eq!(h.drew.len(), 3);
        assert!(h.drew.contains(&Camera) && h.drew.contains(&Preview) && h.drew.contains(&Doc(0)));
        assert_eq!(got, PaneEvent::Activate(0));
    }

    /// A press anywhere in the body of a pane (not only on its tab) makes it the pane used last: the tools follow what is in front.
    #[test]
    fn a_press_in_a_pane_makes_it_the_one_used_last() {
        let ctx = egui::Context::default();
        let mut h = Host { drew: vec![], click: None };
        let mut p = with(&[Doc(0), Preview]);
        p.split_off_one();
        assert_eq!(p.layout(), vec![vec![Doc(0)], vec![Preview]]);
        p.select(Doc(0));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0));
        let mut frame = |p: &mut Panes, events: Vec<egui::Event>| {
            ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                p.show(&mut h, ui);
            })
            .textures_delta
            .clear();
        };
        frame(&mut p, vec![]);
        for (x, pane) in [(800.0, 1), (200.0, 0), (750.0, 1)] {
            let at = egui::pos2(x, 400.0);
            let press = |down| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
            frame(&mut p, vec![egui::Event::PointerMoved(at), press(true)]);
            frame(&mut p, vec![press(false)]);
            assert_eq!(p.focus, pane, "a press at x = {x}");
            assert_eq!(p.take_gone_to(), Some([Doc(0), Preview][pane]));
            assert_eq!(p.drawing_in_front(), pane == 0);
        }
    }
}

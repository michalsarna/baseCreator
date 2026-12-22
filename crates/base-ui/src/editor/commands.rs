//! Editing commands on the selection: move, delete, copy and paste, align, flip, rotate, order, group and lock.
use super::EditorHost;
use crate::i18n::{tr, trf};
use base_core::geom::{Pt, Rect, Xf};
use base_core::groups::{GroupError, Unit, MAX_DEPTH};
use base_core::scene::Shape;

/// What the selection is made of: whole groups (the outermost that are selected completely) and single shapes, also single shapes and
/// groups picked inside a group. A shape on a hidden layer does not keep its group from being whole.
pub(crate) fn selection_units<H: EditorHost + ?Sized>(h: &H) -> Vec<Unit> {
    h.scene().units(&h.ed().sel, &|s| !h.layer_visible(s.layer))
}

/// The editing commands. Implemented for every `EditorHost`.
pub trait EditorCommands: EditorHost {
    fn transform_selection(&mut self, xf: Xf) {
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        for id in self.ed().sel.clone() {
            if let Some(s) = self.scene_mut().unlocked_mut(id) {
                s.xf = s.xf.then(xf);
            }
        }
        self.touch();
    }

    fn delete_selection(&mut self) {
        // While the photo editor is open, Delete makes its selection white; the picture being edited stays.
        if super::photo_edit::take_clip(self, super::photo_edit::ClipCmd::Clear) {
            return;
        }
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        if self.ed().sel.is_empty() {
            return;
        }
        self.checkpoint();
        let sel = std::mem::take(&mut self.ed_mut().sel);
        // Locked shapes survive and stay selected.
        self.scene_mut().shapes.retain(|s| !sel.contains(&s.id) || s.locked);
        self.ed_mut().sel = sel.into_iter().filter(|id| self.scene().shape(*id).is_some()).collect();
    }

    fn copy(&mut self) {
        // While the photo editor is open, its selection is copied.
        if super::photo_edit::take_clip(self, super::photo_edit::ClipCmd::Copy) {
            return;
        }
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        // A copy of a locked object is a normal, editable object.
        let copy: Vec<Shape> = self.scene().copy_units(&selection_units(self)).into_iter().map(|mut s| { s.locked = false; s }).collect();
        if !copy.is_empty() {
            self.ed_mut().clipboard_image_at_copy = self.clipboard_image().map(|c| c.fingerprint());
        }
        self.ed_mut().clipboard = copy;
    }

    /// Paste the shapes copied in the program or, when a picture came into the clipboard of the system after them (or there are
    /// none), open the import window with that picture.
    fn paste(&mut self) {
        if super::photo_edit::take_clip(self, super::photo_edit::ClipCmd::Paste) {
            return;
        }
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        if let Some(img) = self.clipboard_image() {
            if self.ed().clipboard.is_empty() || self.ed().clipboard_image_at_copy != Some(img.fingerprint()) {
                self.paste_picture(img.w, img.h, &img.rgba);
                return;
            }
        }
        if self.ed().clipboard.is_empty() {
            return;
        }
        self.checkpoint();
        self.ed_mut().sel.clear();
        // Pasted groups get their own group ids so they do not merge with the originals.
        let mut gmap: std::collections::HashMap<u64, u64> = Default::default();
        for mut s in self.ed().clipboard.clone() {
            s.xf = s.xf.then(Xf::translate(5.0, 5.0));
            self.scene_mut().renew_groups(&mut s, &mut gmap);
            let id = self.scene_mut().add_shape(s);
            self.ed_mut().sel.push(id);
        }
        // Next paste lands a bit further away.
        let next = self.ed().sel.iter().filter_map(|i| self.scene().shape(*i).cloned()).collect();
        self.ed_mut().clipboard = next;
    }

    /// Open the import window with a pasted picture (RGBA pixels), its longer side half of the shorter side of the work area.
    fn paste_picture(&mut self, w: u32, h: u32, rgba: &[u8]) {
        if super::photo_edit::take_clip(self, super::photo_edit::ClipCmd::Paste) {
            return;
        }
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        let (bw, bh) = self.work_size();
        let longest = (bw.min(bh) * 0.5).clamp(10.0, 200.0);
        match base_core::image::ImageData::from_rgba(w, h, rgba, &tr("Pasted image"), longest) {
            Ok(im) => self.ed_mut().img_dlg = Some(super::ImgDlg::new(None, im)),
            Err(e) => self.say(trf("Import failed: {}", &[&e])),
        }
    }

    fn duplicate(&mut self) {
        // Not while the photo editor is open: its Copy and Paste would put the clipboard on the page.
        if self.ed().photo_dlg.is_some() {
            return;
        }
        if self.ed().locked {
            return self.say(crate::protect_ui::locked_message());
        }
        self.copy();
        self.paste();
    }

    fn select_all(&mut self) {
        if super::photo_edit::take_clip(self, super::photo_edit::ClipCmd::SelectAll) {
            return;
        }
        let vis: Vec<u64> = self.scene().shapes.iter().filter(|s| self.layer_visible(s.layer)).map(|s| s.id).collect();
        self.ed_mut().sel = vis;
    }

    fn align(&mut self, mode: u8) {
        let Some(b) = self.sel_bounds() else { return };
        // A whole group is one object: what lies in it keeps its place in it.
        let units = selection_units(self);
        // A selected ghost of the other side is the reference everything aligns to; else a single object aligns to the bed, several
        // align to each other.
        let target = if let Some(g) = self.ghost_sel_bounds() {
            g
        } else if units.len() == 1 {
            Rect { min: Pt::new(0.0, 0.0), max: { let (w, h) = self.work_size(); Pt::new(w, h) } }
        } else {
            b
        };
        self.checkpoint();
        self.move_units(&units, |sb| match mode {
            0 => (target.min.x - sb.min.x, 0.0),
            1 => (target.center().x - sb.center().x, 0.0),
            2 => (target.max.x - sb.max.x, 0.0),
            3 => (0.0, target.min.y - sb.min.y),
            4 => (0.0, target.center().y - sb.center().y),
            _ => (0.0, target.max.y - sb.max.y),
        });
    }

    /// Move every unit as one by what `by` says for the box of its selected shapes. The shapes of a group on hidden layers go with it; a
    /// group with a locked shape stays where it is, as the locked shape does.
    fn move_units(&mut self, units: &[Unit], by: impl Fn(Rect) -> (f64, f64)) {
        for u in units {
            let ids = self.scene().unit_members(u);
            let locked = ids.iter().any(|id| self.scene().shape(*id).is_some_and(|s| s.locked));
            let Some(b) = self.scene().bounds_of(&u.ids).filter(|_| !locked) else { continue };
            let (dx, dy) = by(b);
            for id in ids {
                if let Some(s) = self.scene_mut().unlocked_mut(id) {
                    s.xf = s.xf.then(Xf::translate(dx, dy));
                }
            }
        }
    }

    /// Move the selected objects so that their centres coincide, at the centre of the whole selection. A group
    /// counts as one object. With the small shape inside the large one, the large one stays where it is.
    fn center_on_each_other(&mut self) {
        let Some(all) = self.sel_bounds() else { return };
        // On a selected ghost of the other side when there is one: it stays where it is.
        let ghost = self.ghost_sel_bounds();
        let target = ghost.map_or(all.center(), |g| g.center());
        // Objects are single shapes or whole groups, also those picked inside a group.
        let units = selection_units(self);
        if units.len() < 2 && ghost.is_none() {
            return;
        }
        self.checkpoint();
        self.move_units(&units, |b| (target.x - b.center().x, target.y - b.center().y));
    }

    fn flip(&mut self, horizontal: bool) {
        if let Some(b) = self.sel_bounds() {
            self.checkpoint();
            let c = b.center();
            self.transform_selection(if horizontal { Xf::scale_about(-1.0, 1.0, c) } else { Xf::scale_about(1.0, -1.0, c) });
        }
    }

    fn rotate_sel(&mut self, deg: f64) {
        if let Some(b) = self.sel_bounds() {
            self.checkpoint();
            self.transform_selection(Xf::rotate_about(deg.to_radians(), b.center()));
        }
    }

    fn center_on_bed(&mut self) {
        if let Some(b) = self.sel_bounds() {
            self.checkpoint();
            let c = b.center();
            let (bw, bh) = self.work_size();
            let t = Xf::translate(bw / 2.0 - c.x, bh / 2.0 - c.y);
            self.transform_selection(t);
        }
    }

    fn to_path(&mut self) {
        if self.ed().sel.is_empty() {
            return;
        }
        self.checkpoint();
        for id in self.ed().sel.clone() {
            if let Some(s) = self.scene_mut().unlocked_mut(id) {
                s.bake();
            }
        }
    }

    fn reorder(&mut self, front: bool) {
        self.checkpoint();
        let sel = self.scene().unlocked_ids(&self.ed().sel);
        let (a, b): (Vec<Shape>, Vec<Shape>) = std::mem::take(&mut self.scene_mut().shapes).into_iter().partition(|s| sel.contains(&s.id));
        self.scene_mut().shapes = if front { [b, a].concat() } else { [a, b].concat() };
    }

    /// Group the selected shapes. Layers are untouched; a group moves, scales and selects as one. Groups among them stay groups inside
    /// the new one.
    fn group_selection(&mut self) {
        let units = selection_units(self);
        // Looked at before the step to undo is kept: a refusal leaves nothing behind (what was undone can still be done again).
        let done = self.scene().can_group(&units);
        if done.is_ok() {
            self.checkpoint();
            let _ = self.scene_mut().group_units(&units);
        }
        self.say(match done {
            Ok(_) => tr("Grouped. The objects keep their layers.").to_string(),
            Err(GroupError::TooFew) => tr("Select at least two objects to group.").to_string(),
            Err(GroupError::OneGroup) => tr("The selected objects are one group already.").to_string(),
            Err(GroupError::TooDeep) => trf("At most {} groups can lie one in another.", &[&MAX_DEPTH]),
        });
    }

    /// Lock or unlock the selected objects (a group is selected as a whole, so it locks as a whole).
    fn lock_selection(&mut self, lock: bool) {
        if !self.ed().sel.iter().any(|id| self.scene().shape(*id).is_some_and(|s| s.locked != lock)) {
            return;
        }
        self.checkpoint();
        let mut n = 0;
        for id in self.ed().sel.clone() {
            if let Some(s) = self.scene_mut().shape_mut(id) {
                if s.locked != lock {
                    s.locked = lock;
                    n += 1;
                }
            }
        }
        self.ed_mut().node_sel.clear();
        self.say(if lock { trf("Locked {} object(s).", &[&n]) } else { trf("Unlocked {} object(s).", &[&n]) });
    }

    /// Take the selected groups apart by one step, the one made last: the groups inside them stay groups. A single shape selected
    /// inside a group leaves the group it lies in.
    fn ungroup_selection(&mut self) {
        if !self.ed().sel.iter().any(|id| self.scene().shape(*id).is_some_and(|s| s.group.is_some())) {
            return;
        }
        let units = selection_units(self);
        self.checkpoint();
        self.scene_mut().ungroup_units(&units);
    }
}

impl<T: EditorHost> EditorCommands for T {}

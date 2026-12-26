//! Cutting the selected texts into their lines, their words or their letters (in the menu of the right button): each piece becomes a
//! text of its own where it stood, with the font, the layer and the group of the text. Spaces and line ends are left out.
use super::EditorHost;
use crate::i18n::trf;
use base_core::scene::{Kind, Shape};
use base_core::text_split::{count, split, Split};

/// The ways to cut, with the English words of their entries in the menu and their icons.
pub const WAYS: [(Split, &str, &str); 3] = [(Split::Lines, "Split into lines", "split-lines"), (Split::Words, "Split into words", "split-words"), (Split::Letters, "Split into letters", "split-letters")];

/// The selected texts that can be cut `how`: unlocked, and more than one piece.
fn texts<H: EditorHost + ?Sized>(h: &H, how: Split) -> Vec<u64> {
    h.ed().sel.iter().copied().filter(|id| h.scene().shape(*id).is_some_and(|s| !s.locked && matches!(&s.kind, Kind::Text(t) if count(t, how) > 1))).collect()
}

/// Can a selected text be cut `how`?
pub fn can_split<H: EditorHost + ?Sized>(h: &H, how: Split) -> bool {
    !h.ed().locked && !texts(h, how).is_empty()
}

/// Cut the selected texts `how`, in one step of undo; the pieces are selected, each in the place of the text in the order of drawing.
pub fn split_texts<H: EditorHost + ?Sized>(h: &mut H, how: Split) {
    let ids = texts(h, how);
    if ids.is_empty() || h.ed().locked {
        return;
    }
    h.checkpoint();
    let mut sel = vec![];
    for id in ids {
        let Some(at) = h.scene().shapes.iter().position(|s| s.id == id) else { continue };
        let s = h.scene().shapes[at].clone();
        let Kind::Text(t) = &s.kind else { continue };
        let pieces = split(t, how);
        let scene = h.scene_mut();
        scene.shapes.remove(at);
        for (k, (piece, xf)) in pieces.into_iter().enumerate() {
            let new = scene.add_shape(Shape { kind: Kind::Text(piece), xf: xf.then(s.xf), bent: None, rounded: None, ..s.clone() });
            // Where the text was among the others, not on top of them all.
            if let Some(made) = scene.shapes.pop() {
                scene.shapes.insert(at + k, made);
            }
            sel.push(new);
        }
    }
    let n = sel.len();
    h.ed_mut().sel = sel;
    h.ed_mut().node_sel.clear();
    h.touch();
    h.say(trf("Cut into {} texts.", &[&n]));
}

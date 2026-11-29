//! The note that objects lie beside the work area (or beside the work areas of the sides or faces of the job): a job is made only
//! of what lies at least partly on its work area, so these are not in the preview, in the G-code or on the machine; and that
//! objects reach beyond its edge (they are in the job, but the machine may not reach all of them). Told when the
//! person opens the preview, shows the G-code or starts the machine; it stays in the middle of the window, half as big again as
//! the text around it, until it is closed or the next one comes.
use crate::i18n::trf;
use egui::RichText;

/// What the note says: how many objects lie wholly beside the work area (`count`) and how many reach beyond its edge (`partly`),
/// and whether the job has more than one work area (the sides or faces).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outside {
    pub count: usize,
    pub partly: usize,
    pub several: bool,
}

thread_local! {
    /// The note being shown (kept here, not in the memory of egui: the programs tell it where they have no `egui::Context`).
    /// Of the thread of the interface, which tells it and draws it.
    static NOTE: std::cell::Cell<Option<Outside>> = const { std::cell::Cell::new(None) };
}

fn id() -> egui::Id {
    egui::Id::unique("area_note_outside")
}

/// Tell the person that `count` objects lie beside the work area and `partly` reach beyond its edge (`several`: the work areas of
/// the sides or faces). Nothing is shown for none, and an older note goes.
pub fn tell(count: usize, partly: usize, several: bool) {
    NOTE.with(|n| n.set((count + partly > 0).then_some(Outside { count, partly, several })));
}

/// The note shown now, if one is.
pub fn shown() -> Option<Outside> {
    NOTE.with(|n| n.get())
}

/// The words of the note.
pub fn text(o: Outside) -> String {
    let mut out = vec![];
    if o.count > 0 {
        out.push(if o.several {
            trf("{} object(s) lie outside the work areas of their sides and are not in the job.", &[&o.count])
        } else {
            trf("{} object(s) lie outside the work area and are not in the job.", &[&o.count])
        });
    }
    if o.partly > 0 {
        out.push(if o.several {
            trf("{} object(s) reach beyond the edges of the work areas of their sides.", &[&o.partly])
        } else {
            trf("{} object(s) reach beyond the edge of the work area.", &[&o.partly])
        });
    }
    out.join(" ")
}

/// Draw the note, every frame (nothing while there is none).
pub fn show(ctx: &egui::Context) {
    let Some(o) = shown() else { return };
    let mut close = false;
    // In the middle of the window and half as big again as the text around it, so that it is seen.
    const BIG: f32 = 1.5;
    egui::Area::new(id().with("area"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            let orange = egui::Color32::from_rgb(0xe8, 0x7a, 0x14);
            let size = egui::TextStyle::Body.resolve(ui.style()).size * BIG;
            let frame = egui::Frame::window(ui.style()).stroke(egui::Stroke::new(1.5 * BIG, orange)).inner_margin(egui::Margin::symmetric((12.0 * BIG) as i8, (8.0 * BIG) as i8));
            frame.show(ui, |ui| {
                ui.set_max_width(520.0 * BIG);
                ui.spacing_mut().item_spacing.x *= BIG;
                ui.horizontal_top(|ui| {
                    ui.label(RichText::new("⚠").color(orange).strong().size(size));
                    ui.add(egui::Label::new(RichText::new(text(o)).size(size)).wrap());
                    if ui.add(egui::Button::new(RichText::new("×").size(size))).on_hover_text(crate::i18n::tr("Close")).clicked() {
                        close = true;
                    }
                });
            });
        });
    if close {
        tell(0, 0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_is_told_shown_replaced_and_gone_with_none() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        tell(0, 0, false);
        assert_eq!(shown(), None);
        tell(3, 0, false);
        assert_eq!(shown(), Some(Outside { count: 3, partly: 0, several: false }));
        // (Words of any language: other tests may switch it.)
        let (off, part) = (text(Outside { count: 3, partly: 0, several: false }), text(Outside { count: 0, partly: 4, several: false }));
        assert!(off.contains('3') && part.contains('4') && off != part);
        assert_eq!(text(Outside { count: 3, partly: 4, several: false }), format!("{off} {part}"), "both, the ones left out first");
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| show(ui.ctx()));
        out.textures_delta.clear();
        tell(5, 1, true);
        assert_eq!(shown(), Some(Outside { count: 5, partly: 1, several: true }), "the next one replaces it");
        tell(0, 2, false);
        assert_eq!(shown().map(|o| o.partly), Some(2), "only reaching beyond the edge");
        tell(0, 0, false);
        assert_eq!(shown(), None, "none: no note");
    }
}

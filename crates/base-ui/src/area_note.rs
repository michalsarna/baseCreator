//! The note that objects lie beside the work area (or beside the work areas of the sides or faces of the job): a job is made only
//! of what lies at least partly on its work area, so these are not in the preview, in the G-code or on the machine. Told when the
//! person opens the preview, shows the G-code or starts the machine; it stays at the bottom of the window, over nothing that
//! asks for an answer, until it is closed or the next one comes.
use crate::i18n::trf;
use egui::RichText;

/// What the note says: how many objects, and whether the job has more than one work area (the sides or faces).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outside {
    pub count: usize,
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

/// Tell the person that `count` objects lie beside the work area (`several`: the work areas of the sides or faces). Nothing is
/// shown for none, and an older note goes.
pub fn tell(count: usize, several: bool) {
    NOTE.with(|n| n.set((count > 0).then_some(Outside { count, several })));
}

/// The note shown now, if one is.
pub fn shown() -> Option<Outside> {
    NOTE.with(|n| n.get())
}

/// The words of the note.
pub fn text(o: Outside) -> String {
    if o.several {
        trf("{} object(s) lie outside the work areas of their sides and are not in the job.", &[&o.count])
    } else {
        trf("{} object(s) lie outside the work area and are not in the job.", &[&o.count])
    }
}

/// Draw the note, every frame (nothing while there is none).
pub fn show(ctx: &egui::Context) {
    let Some(o) = shown() else { return };
    let mut close = false;
    egui::Area::new(id().with("area"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -36.0))
        .order(egui::Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            let orange = egui::Color32::from_rgb(0xe8, 0x7a, 0x14);
            egui::Frame::window(ui.style()).stroke(egui::Stroke::new(1.5, orange)).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_max_width(520.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("⚠").color(orange).strong());
                    ui.label(text(o));
                    if ui.small_button("×").on_hover_text(crate::i18n::tr("Close")).clicked() {
                        close = true;
                    }
                });
            });
        });
    if close {
        tell(0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_is_told_shown_replaced_and_gone_with_none() {
        let ctx = egui::Context::default();
        crate::fonts::install(&ctx);
        tell(0, false);
        assert_eq!(shown(), None);
        tell(3, false);
        assert_eq!(shown(), Some(Outside { count: 3, several: false }));
        assert!(text(Outside { count: 3, several: false }).contains('3'));
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| show(ui.ctx()));
        out.textures_delta.clear();
        tell(5, true);
        assert_eq!(shown(), Some(Outside { count: 5, several: true }), "the next one replaces it");
        tell(0, false);
        assert_eq!(shown(), None, "none: no note");
    }
}

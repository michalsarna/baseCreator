//! The rows of a layer for a speed of its own for the short lines (`base_core::short_lines`).
use crate::i18n::tr;
use crate::units_ui::{drag_len, UnitAfter};
use base_core::short_lines::ShortLines;
use base_core::units::Units;

/// The rows in a grid of two columns; `speed` is the one of the layer. Returns whether something changed.
pub fn rows(ui: &mut egui::Ui, units: Units, speed: f64, short: &mut Option<ShortLines>) -> bool {
    let mut changed = false;
    let mut on = short.is_some();
    let tip = tr("Lines shorter than the length below get a speed of their own, so small letters and details come out cleaner. A long curve keeps the speed of the layer.");
    ui.label(tr("Slower on short lines")).on_hover_text(tip);
    if ui.checkbox(&mut on, "").on_hover_text(tip).changed() {
        *short = on.then(|| ShortLines::for_speed(speed));
        changed = true;
    }
    ui.end_row();
    if let Some(s) = short {
        ui.label(tr("Shorter than"));
        changed |= drag_len(ui, units, &mut s.below, 0.1, Some((0.1, 10_000.0))).changed();
        ui.end_row();
        ui.label(tr("Speed of short lines"));
        changed |= ui.add(egui::DragValue::new(&mut s.speed).range(1.0..=100000.0).unit(" mm/min")).changed();
        ui.end_row();
    }
    changed
}

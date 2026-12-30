//! A speed of its own for the short lines of a layer: small letters and details come out cleaner when the machine goes slower there,
//! and the long lines keep the speed of the layer.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShortLines {
    /// Lines shorter than this (mm, along the whole line: a circle by its way round) are short.
    pub below: f64,
    /// Their speed (mm/min).
    pub speed: f64,
}

impl ShortLines {
    /// What is offered when it is switched on for a layer of this speed.
    pub fn for_speed(speed: f64) -> ShortLines {
        ShortLines { below: 10.0, speed: (speed / 2.0).round().max(1.0) }
    }

    pub fn is_short(&self, length: f64) -> bool {
        length < self.below
    }

    /// Are the numbers usable (from a file)?
    pub fn check(&self) -> Result<(), String> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if !ok(self.below, 0.01, 100_000.0) || !ok(self.speed, 1.0, 100_000.0) {
            return Err("a number of the short lines is out of range".into());
        }
        Ok(())
    }
}

/// The speed of a line of this length on a layer of `speed`.
pub fn speed_of(short: Option<ShortLines>, speed: f64, length: f64) -> f64 {
    short.filter(|s| s.is_short(length)).map_or(speed, |s| s.speed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lines_under_the_limit_have_their_own_speed() {
        let s = ShortLines::for_speed(3000.0);
        assert_eq!((s.below, s.speed), (10.0, 1500.0));
        assert_eq!(speed_of(Some(s), 3000.0, 9.9), 1500.0);
        assert_eq!(speed_of(Some(s), 3000.0, 10.0), 3000.0);
        assert_eq!(speed_of(None, 3000.0, 1.0), 3000.0);
        assert!(s.check().is_ok());
        assert!(ShortLines { below: f64::NAN, ..s }.check().is_err());
        assert!(ShortLines { speed: 0.0, ..s }.check().is_err());
    }
}

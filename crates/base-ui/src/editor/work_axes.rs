//! How the work area counts its numbers (the rulers, the grid, the pointer in the status bar, X and Y in Properties): as the machine
//! counts them in its G-code. The shapes keep their own coordinates (millimetres from the top left, y down); only what is shown and
//! typed is counted from the zero of the machine, in its directions. A machine with its zero at the front left shows 0 at the bottom
//! left and the numbers grow up and to the right; one with its zero in the middle of the material shows negative numbers to the left
//! and below it.
use base_core::geom::{Pt, Rect};

/// The number shown along each axis of the screen for a point of the work area: `a + d * mm`, as `(a, d)`; `d` is 1 or -1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkAxes {
    /// Along the screen's x (the horizontal ruler).
    pub x: (f64, f64),
    /// Along the screen's y (the vertical ruler).
    pub y: (f64, f64),
}

impl WorkAxes {
    /// The numbers of the work area itself: the zero at the top left, y down.
    pub const SCREEN: WorkAxes = WorkAxes { x: (0.0, 1.0), y: (0.0, 1.0) };

    /// The zero at the front left (the bottom left of a work area `h` millimetres high), Y up: as GRBL counts.
    pub fn front_left(h: f64) -> WorkAxes {
        WorkAxes { x: (0.0, 1.0), y: (h, -1.0) }
    }

    /// From the machine's coordinates of a point of the work area (an affine map: corners, flips and quarter turns). Each axis of the
    /// screen shows the machine coordinate that changes along it (a machine turned a quarter turn shows its Y along the screen's x).
    pub fn from_machine(map: impl Fn(Pt) -> (f64, f64)) -> WorkAxes {
        let (o, ex, ey) = (map(Pt::new(0.0, 0.0)), map(Pt::new(1.0, 0.0)), map(Pt::new(0.0, 1.0)));
        let along = |e: (f64, f64)| {
            let (dx, dy) = (e.0 - o.0, e.1 - o.1);
            if dx.abs() >= dy.abs() { (o.0, dx.signum()) } else { (o.1, dy.signum()) }
        };
        WorkAxes { x: along(ex), y: along(ey) }
    }

    /// The numbers shown for a point of the work area.
    pub fn shown(&self, p: Pt) -> Pt {
        Pt::new(self.x.0 + self.x.1 * p.x, self.y.0 + self.y.1 * p.y)
    }

    /// The point of the work area of shown numbers.
    pub fn point(&self, s: Pt) -> Pt {
        Pt::new((s.x - self.x.0) / self.x.1, (s.y - self.y.0) / self.y.1)
    }

    /// The point of the work area that shows 0, 0: where the grid starts.
    pub fn zero(&self) -> Pt {
        self.point(Pt::new(0.0, 0.0))
    }

    /// The smallest shown numbers of a box (its corner nearest to the zero side: the bottom left when Y goes up): X and Y of
    /// Properties.
    pub fn corner(&self, r: &Rect) -> Pt {
        let (a, b) = (self.shown(r.min), self.shown(r.max));
        Pt::new(a.x.min(b.x), a.y.min(b.y))
    }

    /// A move of the work area (millimetres) that changes the shown numbers by `(dx, dy)`.
    pub fn delta(&self, dx: f64, dy: f64) -> (f64, f64) {
        (dx * self.x.1, dy * self.y.1)
    }

    /// `p` on the grid that goes through the zero; `to_line` gives the nearest line of the grid along one axis, from the zero.
    pub fn snap(&self, p: Pt, to_line: impl Fn(f64) -> f64) -> Pt {
        let z = self.zero();
        Pt::new(z.x + to_line(p.x - z.x), z.y + to_line(p.y - z.y))
    }

    /// The first line of a grid of `step` millimetres through the zero at or after 0 (millimetres of the work area along one axis).
    pub fn first_line(zero: f64, step: f64) -> f64 {
        zero - (zero / step).floor() * step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_front_left_zero_counts_up_from_the_bottom_left_and_a_middle_one_has_negative_numbers() {
        // A work area 300 x 200: the bottom left is 0, 0 and the top right is 300, 200.
        let a = WorkAxes::front_left(200.0);
        assert_eq!(a.shown(Pt::new(0.0, 200.0)), Pt::new(0.0, 0.0));
        assert_eq!(a.shown(Pt::new(300.0, 0.0)), Pt::new(300.0, 200.0));
        assert_eq!(a.zero(), Pt::new(0.0, 200.0));
        // The zero in the middle: left of it and below it the numbers are negative.
        let mid = WorkAxes::from_machine(|p| (p.x - 150.0, (200.0 - p.y) - 100.0));
        assert_eq!(mid.zero(), Pt::new(150.0, 100.0));
        assert_eq!(mid.shown(Pt::new(0.0, 200.0)), Pt::new(-150.0, -100.0));
        assert_eq!(mid.shown(Pt::new(300.0, 0.0)), Pt::new(150.0, 100.0));
        // A box: X and Y are its bottom left corner.
        let r = Rect { min: Pt::new(10.0, 20.0), max: Pt::new(40.0, 50.0) };
        assert_eq!(a.corner(&r), Pt::new(10.0, 150.0));
        assert_eq!(mid.corner(&r), Pt::new(-140.0, 50.0));
        // Y up: a bigger Y moves the box up (to a smaller y of the work area).
        assert_eq!(a.delta(5.0, 5.0), (5.0, -5.0));
        assert_eq!(a.point(a.shown(Pt::new(12.5, 7.0))), Pt::new(12.5, 7.0));
    }

    #[test]
    fn a_machine_counting_leftwards_or_turned_shows_its_own_numbers() {
        // LightCreator's front-right zero counts X to the left from the right edge.
        let right = WorkAxes::from_machine(|p| (300.0 - p.x, 200.0 - p.y));
        assert_eq!(right.shown(Pt::new(300.0, 200.0)), Pt::new(0.0, 0.0));
        assert_eq!(right.shown(Pt::new(0.0, 200.0)).x, 300.0);
        assert_eq!(right.corner(&Rect { min: Pt::new(10.0, 20.0), max: Pt::new(40.0, 50.0) }), Pt::new(260.0, 150.0));
        // Turned a quarter turn: the screen's x shows the machine's Y.
        let turned = WorkAxes::from_machine(|p| (300.0 - p.y, p.x));
        assert_eq!(turned.x, (0.0, 1.0));
        assert_eq!(turned.y, (300.0, -1.0));
    }

    #[test]
    fn the_grid_goes_through_the_zero() {
        let a = WorkAxes::front_left(205.0);
        assert_eq!(a.snap(Pt::new(11.0, 196.0), |v| (v / 10.0).round() * 10.0), Pt::new(10.0, 195.0));
        assert_eq!(WorkAxes::first_line(205.0, 10.0), 5.0);
        assert_eq!(WorkAxes::first_line(0.0, 10.0), 0.0);
        assert_eq!(WorkAxes::SCREEN.snap(Pt::new(11.0, 196.0), |v| (v / 10.0).round() * 10.0), Pt::new(10.0, 200.0));
    }
}

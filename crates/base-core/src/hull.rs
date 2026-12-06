//! The convex hull of points: the outline a rubber band round them makes (the frame round the outline of a job).

/// The convex hull of the points (counter-clockwise, no point twice).
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut p: Vec<(f64, f64)> = points.iter().copied().filter(|q| q.0.is_finite() && q.1.is_finite()).collect();
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(f64, f64)> = vec![];
    for pass in 0..2 {
        let start = hull.len();
        let it: Box<dyn Iterator<Item = &(f64, f64)>> = if pass == 0 { Box::new(p.iter()) } else { Box::new(p.iter().rev()) };
        for &q in it {
            while hull.len() >= start + 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], q) <= 0.0 {
                hull.pop();
            }
            hull.push(q);
        }
        hull.pop();
    }
    hull
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hull_is_the_rubber_band_round_the_points() {
        let pts = [(0.0, 0.0), (10.0, 0.0), (5.0, 2.0), (10.0, 10.0), (0.0, 10.0), (5.0, 5.0), (0.0, 0.0)];
        let h = convex_hull(&pts);
        assert_eq!(h.len(), 4, "the inner points and the double one are left out: {h:?}");
        assert!(h.contains(&(10.0, 10.0)) && !h.contains(&(5.0, 5.0)));
        assert_eq!(convex_hull(&[(1.0, 1.0)]).len(), 1);
    }
}

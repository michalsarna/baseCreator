//! How long a frame takes while a drawing is dragged and turned: the measurement of `scripts/perf.sh`, the same for every program.
use crate::editor::EditorCommands;
use base_core::bezier::{Contour, Node};
use base_core::geom::{Pt, Xf};
use base_core::scene::Kind;
use std::time::Instant;

/// A drawing as people have it: traced pictures (many curves), texts and many small shapes, all in one group, which is selected.
pub fn drawing<A: EditorCommands>(a: &mut A) {
    let blob = |cx: f64, cy: f64, seed: f64| {
        let n = 60;
        let at = |i: usize| {
            let t = (i % n) as f64 / n as f64 * std::f64::consts::TAU;
            let r = 2.6 * (1.0 + 0.2 * (t * 7.0 + seed).sin() + 0.08 * (t * 23.0 + seed).cos());
            Pt::new(cx + r * t.cos(), cy + r * t.sin())
        };
        let node = |i: usize| {
            let (a, p, b) = (at(i + n - 1), at(i), at(i + 1));
            let d = Pt::new((b.x - a.x) / 6.0, (b.y - a.y) / 6.0);
            Node { p, hin: Pt::new(p.x - d.x, p.y - d.y), hout: Pt::new(p.x + d.x, p.y + d.y), smooth: true }
        };
        Contour { nodes: (0..n).map(node).collect(), closed: true }
    };
    let (s, mut ids) = (a.scene_mut(), vec![]);
    for k in 0..12 {
        let cs = (0..60).map(|j| blob((j % 10) as f64 * 6.0, (j / 10) as f64 * 6.0, j as f64)).collect();
        ids.push(s.add(0, Kind::Bezier(cs), Xf::translate(10.0 + (k % 4) as f64 * 65.0, 10.0 + (k / 4) as f64 * 45.0)));
    }
    for k in 0..20 {
        let t = base_core::text::TextData { text: format!("Merry Christmas {k}"), size: 8.0, ..Default::default() };
        ids.push(s.add(1, Kind::Text(t), Xf::translate(20.0 + (k % 4) as f64 * 60.0, 150.0 + (k / 4) as f64 * 9.0)));
    }
    for k in 0..300 {
        ids.push(s.add(2, Kind::Ellipse { w: 3.0, h: 3.0 }, Xf::translate(10.0 + (k % 60) as f64 * 4.0, 200.0 + (k / 60) as f64 * 4.0)));
    }
    a.ed_mut().sel = ids;
    a.group_selection();
}

/// Drag the selection, then turn it, in a window of 1600 × 1000 points; `draw` is a frame of the program, `report` gets what was
/// measured (`drag` or `turn`), the middle time of a frame in milliseconds and the details.
pub fn measure<A: EditorCommands>(a: &mut A, name: &str, mut draw: impl FnMut(&mut A, &mut egui::Ui), report: impl Fn(&str, f64, &str), ctx: &egui::Context) {
    let mut time = 0.0;
    let mut frame = |a: &mut A, events: Vec<egui::Event>| -> (f64, f64) {
        time += 1.0 / 60.0;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() };
        let t = Instant::now();
        let mut out = ctx.run_ui(input, |ui| draw(a, ui));
        let ui = t.elapsed().as_secs_f64() * 1000.0;
        out.textures_delta.clear();
        let _ = ctx.tessellate(out.shapes, 1.0);
        (ui, t.elapsed().as_secs_f64() * 1000.0)
    };
    a.ed_mut().fit_all_req = true;
    for _ in 0..5 {
        frame(a, vec![]);
    }
    let frames = std::env::var("CREATOR_PERF_FRAMES").ok().and_then(|n| n.parse().ok()).unwrap_or(60usize);
    for turn in [false, true] {
        a.ed_mut().rotate_mode = turn;
        let o = a.ed().canvas_origin;
        let corner = a.sel_bounds().map(|b| b.min);
        let line = a.ed().sel.first().and_then(|id| a.scene().shape(*id)).and_then(|s| s.polys().first().and_then(|p| p.pts.first().copied()));
        let from = a.w2s(o, if turn { corner } else { line }.expect("a selection"));
        let key = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let way = |i: usize| from + egui::vec2(3.0, 2.0) * (i % 40) as f32;
        frame(a, vec![egui::Event::PointerMoved(from)]);
        let grab = frame(a, vec![key(from, true)]).1;
        let mut all: Vec<(f64, f64)> = (1..=frames).map(|i| frame(a, vec![egui::Event::PointerMoved(way(i))])).collect();
        assert!(a.ed().drag.is_some() && a.ed().rotate_mode == turn, "{name}: the drawing is dragged");
        let end = frame(a, vec![key(way(frames), false)]).1;
        all.sort_by(|x, y| x.1.total_cmp(&y.1));
        let (mid, slow) = (all[all.len() / 2], all[all.len() * 95 / 100].1);
        let detail = format!("{name}: {} shapes; a frame, without the painting {:.1}, 95 % under {slow:.1}, grab {grab:.1}, let go {end:.1}", a.scene().shapes.len(), mid.0);
        report(if turn { "turn" } else { "drag" }, mid.1, &detail);
    }
}

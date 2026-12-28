//! The tab of the product preview (`base_ui::mockup_ui`) used as a person does. It is here because base-ui has no window to test in.
use base_core::geom::{Polyline, Pt, Xf};
use base_core::mockup::MockupState;
use base_core::plugins::Registry;
use base_core::scene::{Kind, Scene};
use base_core::units::Units;
use base_ui::mockup_ui::{show, MockupHost, MockupTab};

/// The mirror image is on from the start; a click on it turns the drawing over, and the project gets the choice.
#[test]
fn the_mirror_image_is_on_until_it_is_switched_off() {
    use egui_kittest::kittest::Queryable;
    let shot = std::env::var("BC_MIRROR_SHOT").ok();
    let dir = std::env::temp_dir().join(format!("bc-mockup-mirror-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("t")).unwrap();
    std::fs::write(dir.join("t/plugin.json"), r#"{"id":"t","name":"T","mockups":[{"id":"m","name":"Square","script":"m.rhai"}]}"#).unwrap();
    std::fs::write(dir.join("t/m.rhai"), "fn mockup(p, ctx) { let a = polygon([[0, 0], [300, 0], [300, 300], [0, 300]]); #{ panels: [#{ id: \"front\", under: a, area: [[0, 0], [300, 0], [300, 300], [0, 300]] }] } }").unwrap();
    // For a picture: the plugins of a folder instead of the square.
    let reg = Registry::load(std::env::var("BC_MIRROR_PLUGINS").map(std::path::PathBuf::from).as_deref().unwrap_or(&dir));
    let mut scene = Scene::default();
    // An L: a long side up and a short one to the right.
    let l = [(0.0, 0.0), (30.0, 0.0), (30.0, 90.0), (80.0, 90.0), (80.0, 120.0), (0.0, 120.0)].map(|(x, y)| Pt::new(x, y));
    scene.add(0, Kind::Bezier(vec![base_core::bezier::Contour::from_polyline(&Polyline::new(l.to_vec(), true))]), Xf::IDENTITY);
    scene.add(0, Kind::Ellipse { w: 40.0, h: 40.0 }, Xf::translate(100.0, 40.0));
    let mut h = egui_kittest::Harness::builder().with_accessibility_check(false).with_size([1100.0, 640.0]).with_context_setup(|ctx| {
        base_ui::fonts::install(ctx);
        base_ui::icons::install(ctx);
    }).build_ui_state(|ui, (tab, section): &mut (MockupTab, Option<serde_json::Value>)| {
        let host = MockupHost { app: "lightcreator", slot: 0, registry: &reg, scene: &scene, revision: 1, layer_shown: &|_| true, units: Units::Mm, area: (300.0, 200.0) };
        if let Some(v) = show(ui, tab, &host, section.as_ref()) {
            *section = Some(v);
        }
    }, (MockupTab::default(), None));
    h.run_steps(3);
    assert!(h.state().1.is_none(), "opening the tab changes nothing in the project");
    if let Some(p) = &shot {
        h.render().unwrap().save(format!("{p}-on.png")).unwrap();
    }
    h.get_by_label("Mirror image").click();
    h.run_steps(3);
    if let Some(p) = &shot {
        h.render().unwrap().save(format!("{p}-off.png")).unwrap();
    }
    let read = |v: &Option<serde_json::Value>| serde_json::from_value::<MockupState>(v.clone().unwrap()).unwrap();
    let off = read(&h.state().1);
    assert!(!off.mirror, "it was on; the choice is saved with the project");
    h.get_by_label("Mirror image").click();
    h.run_steps(3);
    let on = read(&h.state().1);
    assert!(on.mirror && on.objects.len() == 2);
    assert!(on.objects.values().zip(off.objects.values()).all(|(a, b)| (a.dx + b.dx).abs() < 1e-6 && a.dx.abs() > 1.0), "turned over about the middle");
    std::fs::remove_dir_all(dir).ok();
}

//! Integration tests: the real UI code, drawn headless by `egui_kittest`.

use std::time::{Duration, Instant};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use evergreen_core::Theme;
use evergreen_ui::EvergreenApp;

fn harness() -> Harness<'static, EvergreenApp> {
    Harness::builder()
        .with_size(egui::vec2(1400.0, 860.0))
        .build_ui_state(|ui, app: &mut EvergreenApp| app.show(ui), EvergreenApp::default())
}

fn open_menu(h: &mut Harness<'_, EvergreenApp>, name: &str) {
    h.get_by_label_contains(name).click();
    h.run();
}

#[test]
fn the_ribbon_counts_up_down_and_back_to_zero() {
    let mut h = harness();
    for (button, count) in [("Erhöhen", 1), ("Erhöhen", 2), ("Verringern", 1), ("Zurücksetzen", 0)] {
        h.get_by_label(button).click();
        h.run();
        assert_eq!(h.state().state.count, count, "{button}");
    }
}

#[test]
fn picking_a_theme_in_the_settings_changes_the_state() {
    let mut h = harness();
    open_menu(&mut h, "Einstellungen");
    h.get_by_label("Dunkel").click();
    h.run();
    assert_eq!(h.state().state.theme, Theme::Dark);
}

#[test]
fn the_version_stands_in_the_bottom_right_corner() {
    let h = harness();
    let version = h.get_by_label(&format!("v{}", evergreen_core::version())).rect();
    assert!(version.right() > 1350.0 && version.bottom() > 800.0, "{version:?}");
}

#[test]
fn a_debug_build_says_so_and_can_simulate_an_update() {
    let mut h = harness();
    h.get_by_label_contains("DEBUG");
    open_menu(&mut h, "Einstellungen");
    open_menu(&mut h, "Debug");
    let width = h.get_by_label("Update simulieren").rect().width();
    assert!((width - 380.0).abs() < 1.0, "{width}");
    h.get_by_label("Update simulieren").click();
    let deadline = Instant::now() + Duration::from_secs(5);
    while h.query_by_label("Aktualisieren und neu starten").is_none() && Instant::now() < deadline {
        h.step();
        std::thread::sleep(Duration::from_millis(10));
    }
    h.get_by_label("Später").click();
    h.run();
    assert!(h.query_by_label("Update verfügbar").is_none());
    h.get_by_label("Update auf 9.9.9");
}

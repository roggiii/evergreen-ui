//! Integration tests: the real UI code, drawn headless by `egui_kittest`.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use evergreen_core::Theme;
use evergreen_ui::EvergreenApp;

fn harness() -> Harness<'static, EvergreenApp> {
    Harness::new_ui_state(|ui, app: &mut EvergreenApp| app.show(ui), EvergreenApp::default())
}

#[test]
fn clicking_increment_raises_the_count_and_the_label_follows() {
    let mut h = harness();
    let before = h.state().state.count;
    h.get_by_label("Increment").click();
    h.run();
    assert!(h.state().state.count > before);
    h.get_by_label_contains("Count: 1");
}

#[test]
fn reset_brings_the_count_back_down() {
    let mut h = harness();
    for _ in 0..3 {
        h.get_by_label("Increment").click();
        h.run();
    }
    let raised = h.state().state.count;
    h.get_by_label("Reset").click();
    h.run();
    assert!(h.state().state.count < raised);
}

#[test]
fn picking_a_theme_changes_the_state() {
    let mut h = harness();
    h.get_by_label("Dark").click();
    h.run();
    assert_eq!(h.state().state.theme, Theme::Dark);
}

#[test]
fn every_control_is_reachable_by_its_visible_label() {
    // Controls expose their visible label to the accessibility tree, so screen readers and
    // automation can find them.
    let h = harness();
    for label in ["Increment", "Decrement", "Reset", "System", "Light", "Dark"] {
        h.get_by_label(label);
    }
}

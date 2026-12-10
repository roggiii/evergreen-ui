// No console window next to the GUI in Windows release builds.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    if std::env::args().any(|arg| arg == "--version") {
        println!("evergreen {}", evergreen_core::version());
        return Ok(());
    }

    // A previous update leaves the replaced program behind (Windows cannot delete it while running).
    if let Ok(exe) = std::env::current_exe() {
        evergreen_update::apply::clean_up_after_update(&exe);
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Evergreen UI")
            .with_inner_size([480.0, 320.0])
            .with_min_inner_size([320.0, 200.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Evergreen UI",
        options,
        Box::new(|cc| Ok(Box::new(evergreen_ui::EvergreenApp::new(cc)))),
    )
}

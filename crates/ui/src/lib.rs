//! The egui interface. All state changes go through [`evergreen_core::Command`].

use std::sync::Arc;

use evergreen_core::{Command, State, Theme};
use evergreen_update::{Config, Status, Updater, UreqHttp};

/// Key under which eframe stores the persisted [`State`].
const STORAGE_KEY: &str = "evergreen.state";

/// The application: the state, the updater and the code that draws them.
pub struct EvergreenApp {
    pub state: State,
    pub updater: Updater,
}

impl Default for EvergreenApp {
    /// No updates and no network: what tests and headless drawing use.
    fn default() -> Self {
        Self {
            state: State::default(),
            updater: Updater::disabled(),
        }
    }
}

impl EvergreenApp {
    /// Restores the saved state, if any, applies its theme and, if allowed, looks for an update.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let state = cc
            .storage
            .and_then(|storage| storage.get_string(STORAGE_KEY))
            .map(|text| State::from_json(&text))
            .unwrap_or_default();
        apply_theme(&cc.egui_ctx, state.theme);

        let config = Config {
            repo: evergreen_core::UPDATE_REPO,
            app_id: "evergreen",
            public_key: evergreen_core::UPDATE_PUBLIC_KEY,
            current: evergreen_update::release::parse_current(evergreen_core::version()),
        };
        let ctx = cc.egui_ctx.clone();
        let mut updater = Updater::new(config, Arc::new(UreqHttp::new(evergreen_core::UPDATE_REPO)))
            .with_wake(move || ctx.request_repaint());
        if state.check_updates_at_start {
            updater.check();
        }
        Self { state, updater }
    }

    /// Draws the whole window content into `ui` and runs the commands the user triggered.
    ///
    /// Kept apart from `eframe::App` so tests can draw it with `egui_kittest` without a window.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let mut commands = Vec::new();

        ui.heading("Evergreen UI");
        ui.label(format!("Count: {}", self.state.count));
        ui.horizontal(|ui| {
            if ui.button("Increment").clicked() {
                commands.push(Command::Increment);
            }
            if ui.button("Decrement").clicked() {
                commands.push(Command::Decrement);
            }
            if ui.button("Reset").clicked() {
                commands.push(Command::Reset);
            }
        });

        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Theme");
            for (theme, name) in [
                (Theme::System, "System"),
                (Theme::Light, "Light"),
                (Theme::Dark, "Dark"),
            ] {
                if ui.selectable_label(self.state.theme == theme, name).clicked() {
                    commands.push(Command::SetTheme(theme));
                }
            }
        });

        ui.separator();
        self.show_updates(ui, &mut commands);
        ui.weak(format!("Version {}", evergreen_core::version()));

        for command in commands {
            self.state.apply(command);
            if let Command::SetTheme(theme) = command {
                apply_theme(ui.ctx(), theme);
            }
        }
    }

    /// The update section: what is going on, and the one button that moves it on.
    fn show_updates(&mut self, ui: &mut egui::Ui, commands: &mut Vec<Command>) {
        let status = self.updater.poll().clone();
        let mut restart = false;
        ui.horizontal(|ui| match &status {
            Status::Unavailable(_) | Status::UpToDate | Status::Idle | Status::Failed(_) => {
                if !matches!(status, Status::Unavailable(_)) && ui.button("Check for updates").clicked() {
                    self.updater.check();
                }
            }
            Status::Checking => {
                ui.spinner();
                ui.label("Checking for updates…");
            }
            Status::Available { version, .. } => {
                if ui.button(format!("Update to {version} and restart")).clicked() {
                    self.updater.download(true);
                }
            }
            Status::Downloading { version } => {
                ui.spinner();
                ui.label(format!("Downloading {version}…"));
            }
            Status::Ready { version } => {
                if ui.button(format!("Restart to finish update to {version}")).clicked() {
                    restart = true;
                }
            }
            Status::Restarting => {
                ui.label("Restarting…");
            }
        });
        match &status {
            Status::UpToDate => {
                ui.label("Evergreen UI is up to date.");
            }
            Status::Failed(why) => {
                ui.colored_label(ui.visuals().error_fg_color, format!("Update failed: {why}"));
            }
            Status::Unavailable(why) => {
                ui.weak(format!("Updates off: {why}."));
            }
            _ => {}
        }
        if !matches!(status, Status::Unavailable(_)) {
            let mut at_start = self.state.check_updates_at_start;
            if ui
                .checkbox(&mut at_start, "Check for updates when Evergreen UI starts")
                .changed()
            {
                commands.push(Command::SetCheckUpdatesAtStart(at_start));
            }
        }
        if restart {
            self.updater.install_and_restart();
        }
        if matches!(self.updater.status(), Status::Restarting) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn apply_theme(ctx: &egui::Context, theme: Theme) {
    ctx.set_theme(match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    });
}

impl eframe::App for EvergreenApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.show(ui));
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STORAGE_KEY, self.state.to_json());
    }
}

//! The egui interface. All state changes go through [`evergreen_core::Command`].

// The submodules are parts of this module, split off for size: they share its imports.
#![allow(clippy::wildcard_imports)]

use std::sync::Arc;

use evergreen_core::{Command, State, Theme};
use evergreen_update::{Config, Status, Updater, UreqHttp};

#[cfg(debug_assertions)]
mod debug_menu;
pub mod mascot;
mod shell;
mod style;
mod update_popup;
mod widgets;
use style::*;
use update_popup::UpdatePopup;
use widgets::*;

/// Key under which eframe stores the persisted [`State`].
const STORAGE_KEY: &str = "evergreen.state";

/// The blue of the selection, the icons and the main button.
const BLUE: egui::Color32 = egui::Color32::from_rgb(15, 108, 189);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(205, 120, 10);

/// The height of the title bar that replaces the one of Windows.
const TITLE_BAR_HEIGHT: f32 = 32.0;
/// Room kept below the page body for the status line and the version.
const FOOTER_HEIGHT: f32 = 40.0;
/// Height of the status line. Fixed, so that nothing moves when its content changes.
const FOOTER_LINE: f32 = 22.0;
/// The menus of the menu bar and their submenus keep one width, whatever is in them.
const MENU_WIDTH: f32 = 380.0;
/// Room for the update part of "Einstellungen", so that the menu keeps its size.
const UPDATES_HEIGHT: f32 = 64.0;

/// A window is open that everything else has to wait for.
fn modal_open(ctx: &egui::Context) -> bool {
    ctx.memory(|m| m.top_modal_layer().is_some())
}

/// The application: the state, the updater and the code that draws them.
pub struct EvergreenApp {
    pub state: State,
    pub updater: Updater,
    /// The window that offers a new version.
    update_popup: UpdatePopup,
    /// The program draws its own title bar (with the link to GitHub); the window has none of Windows.
    pub(crate) own_title_bar: bool,
}

impl Default for EvergreenApp {
    /// No updates and no network: what tests and headless drawing use.
    fn default() -> Self {
        Self {
            state: State::default(),
            updater: Updater::disabled(),
            update_popup: UpdatePopup::default(),
            own_title_bar: true,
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
        Self {
            state,
            updater,
            ..Self::default()
        }
    }
}

impl eframe::App for EvergreenApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.own_title_bar {
            egui::Panel::top("title_bar")
                .frame(egui::Frame::NONE)
                .exact_size(TITLE_BAR_HEIGHT)
                .show(ui, |ui| self.show_title_bar(ui));
        }
        egui::CentralPanel::default().show(ui, |ui| self.show(ui));
        mascot::show(ui.ctx());
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STORAGE_KEY, self.state.to_json());
    }
}

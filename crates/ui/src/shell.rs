//! The frame around the content: menu bar, ribbon and status line.

use crate::*;

impl EvergreenApp {
    /// Draws the whole window content into `ui` and runs the commands the user triggered.
    ///
    /// Kept apart from `eframe::App` so tests can draw it with `egui_kittest` without a window.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let mut commands = Vec::new();
        self.show_menu_bar(ui, &mut commands);
        ui.separator();
        self.show_ribbon(ui, &mut commands);
        self.show_update_popup(ui.ctx());
        ui.separator();

        // The status line has its place at the bottom edge; the content gets what is above it.
        let all = ui.available_rect_before_wrap();
        let split = (all.bottom() - FOOTER_HEIGHT).max(all.top());
        let body = egui::Rect::from_min_max(all.min, egui::pos2(all.right(), split));
        let footer = egui::Rect::from_min_max(egui::pos2(all.left(), split), all.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            ui.shrink_clip_rect(body);
            ui.heading("Evergreen UI");
            ui.label(format!("Zähler: {}", self.state.count));
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            ui.separator();
            self.show_footer(ui);
        });

        for command in commands {
            self.state.apply(command);
            if let Command::SetTheme(theme) = command {
                apply_theme(ui.ctx(), theme);
            }
        }
    }

    /// "Datei" holds what is done to the whole program; "Einstellungen" is a menu of its own.
    fn show_menu_bar(&mut self, ui: &mut egui::Ui, commands: &mut Vec<Command>) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Datei", |ui| {
                ui.set_width(MENU_WIDTH);
                if ui.button("Beenden").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Einstellungen", |ui| {
                ui.set_width(MENU_WIDTH);
                ui.horizontal(|ui| {
                    ui.label("Theme");
                    for (theme, name) in [
                        (Theme::System, "System"),
                        (Theme::Light, "Hell"),
                        (Theme::Dark, "Dunkel"),
                    ] {
                        if ui.selectable_label(self.state.theme == theme, name).clicked() {
                            commands.push(Command::SetTheme(theme));
                        }
                    }
                });
                ui.separator();
                #[cfg(debug_assertions)]
                {
                    self.show_debug_menu(ui);
                    ui.separator();
                }
                ui.scope(|ui| {
                    ui.set_min_height(UPDATES_HEIGHT);
                    self.show_updates(ui, commands);
                });
            });
            if cfg!(debug_assertions) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), show_debug_sign);
            }
        });
    }

    /// The ribbon with the large buttons.
    fn show_ribbon(&mut self, ui: &mut egui::Ui, commands: &mut Vec<Command>) {
        ui.horizontal_wrapped(|ui| {
            if ribbon_button(ui, "Erhöhen", "Zähler um eins erhöhen", plus_icon).clicked() {
                commands.push(Command::Increment);
            }
            if ribbon_button(ui, "Verringern", "Zähler um eins verringern", minus_icon).clicked() {
                commands.push(Command::Decrement);
            }
            ui.separator();
            if ribbon_button(ui, "Zurücksetzen", "Zähler auf null setzen", reset_icon).clicked() {
                commands.push(Command::Reset);
            }
        });
    }

    /// The status line: the version at the very right; a waiting update takes its place.
    fn show_footer(&mut self, ui: &mut egui::Ui) {
        let size = egui::vec2(ui.available_width(), FOOTER_LINE);
        let right_to_left = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(size, right_to_left, |ui| {
            ui.set_min_size(size);
            let label = match self.updater.poll() {
                Status::Available { version, .. } => Some(format!("Update auf {version}")),
                Status::Downloading { version, .. } => Some(format!("Lädt {version}…")),
                Status::Ready { version } => Some(format!("Neu starten für {version}")),
                _ => None,
            };
            match label {
                Some(label) => {
                    if ui.small_button(label).clicked() {
                        self.update_popup.reopen();
                    }
                }
                None => {
                    ui.weak(format!("v{}", evergreen_core::version()));
                }
            }
        });
    }

    /// The update section: what is going on, and the one button that moves it on.
    pub(crate) fn show_updates(&mut self, ui: &mut egui::Ui, commands: &mut Vec<Command>) {
        let status = self.updater.poll().clone();
        let mut restart = false;
        ui.horizontal(|ui| match &status {
            Status::Unavailable(_) | Status::UpToDate | Status::Idle | Status::Failed(_) => {
                if !matches!(status, Status::Unavailable(_)) && ui.button("Nach Updates suchen").clicked() {
                    self.update_popup.reopen();
                    self.updater.check();
                }
            }
            Status::Checking => {
                ui.spinner();
                ui.label("Suche nach Updates…");
            }
            Status::Available { version, .. } => {
                if ui.button(format!("Update auf {version}…")).clicked() {
                    self.update_popup.reopen();
                    ui.close();
                }
            }
            Status::Downloading { version, .. } => {
                ui.spinner();
                ui.label(format!("Lädt {version}…"));
            }
            Status::Ready { version } => {
                if ui.button(format!("Neu starten für {version}")).clicked() {
                    restart = true;
                }
            }
            Status::Restarting => {
                ui.label("Startet neu…");
            }
        });
        match &status {
            Status::UpToDate => {
                ui.label("Programm ist aktuell.");
            }
            Status::Failed(why) => {
                let text = format!("Update fehlgeschlagen: {why}");
                let line = egui::RichText::new(&text).color(ui.visuals().error_fg_color);
                ui.add(egui::Label::new(line).truncate()).on_hover_text(text);
            }
            Status::Unavailable(why) => {
                let text = format!("Updates aus: {why}.");
                ui.add(egui::Label::new(egui::RichText::new(&text).weak()).truncate())
                    .on_hover_text(text);
            }
            _ => {}
        }
        if !matches!(status, Status::Unavailable(_)) {
            let mut at_start = self.state.check_updates_at_start;
            if ui.checkbox(&mut at_start, "Beim Start nach Updates suchen").changed() {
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

/// Says in large letters that this is a debug build.
fn show_debug_sign(ui: &mut egui::Ui) {
    let text = egui::RichText::new(" DEBUG ")
        .size(22.0)
        .strong()
        .color(egui::Color32::WHITE)
        .background_color(ORANGE);
    ui.label(text);
}

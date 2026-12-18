//! The frame around the content: title bar, menu bar, ribbon and status line.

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

/// The colors of the title bar: those of the title bar of Windows 11 in the theme of the program.
struct TitleLook {
    background: egui::Color32,
    text: egui::Color32,
    hover: egui::Color32,
}

impl TitleLook {
    const CLOSE_RED: egui::Color32 = egui::Color32::from_rgb(196, 43, 28);

    fn of(ui: &egui::Ui) -> Self {
        if ui.visuals().dark_mode {
            Self {
                background: egui::Color32::from_rgb(32, 32, 32),
                text: egui::Color32::WHITE,
                hover: egui::Color32::from_white_alpha(15),
            }
        } else {
            Self {
                background: egui::Color32::WHITE,
                text: egui::Color32::BLACK,
                hover: egui::Color32::from_black_alpha(26),
            }
        }
    }
}

/// The icon of the program, shrunk once to a size that stays sharp at 16 points.
fn title_icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    const SIZE: usize = 48;
    let id = egui::Id::unique("title_bar_icon");
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon.png")).ok()?;
    let (width, height) = (icon.width as usize, icon.height as usize);
    // Every new pixel is the average of the old ones it covers, with the transparency counted in.
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (x0, x1) = (x * width / SIZE, ((x + 1) * width / SIZE).max(x * width / SIZE + 1));
            let (y0, y1) = (y * height / SIZE, ((y + 1) * height / SIZE).max(y * height / SIZE + 1));
            let (mut sum, mut count) = ([0.0_f32; 4], 0.0_f32);
            for sy in y0..y1.min(height) {
                for sx in x0..x1.min(width) {
                    let at = (sy * width + sx) * 4;
                    let alpha = f32::from(icon.rgba[at + 3]);
                    for k in 0..3 {
                        sum[k] += f32::from(icon.rgba[at + k]) * alpha;
                    }
                    sum[3] += alpha;
                    count += 1.0;
                }
            }
            let alpha = sum[3] / count.max(1.0);
            for k in 0..3 {
                rgba.push(if sum[3] > 0.0 {
                    (sum[k] / sum[3]).round() as u8
                } else {
                    0
                });
            }
            rgba.push(alpha.round() as u8);
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([SIZE, SIZE], &rgba);
    let texture = ctx.load_texture("title_bar_icon", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// The width of a button of the title bar, as in Windows.
const WINDOW_BUTTON_WIDTH: f32 = 46.0;

/// The three buttons at the right end of the title bar.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl WindowButton {
    fn label(self) -> &'static str {
        match self {
            Self::Minimize => "Fenster minimieren",
            Self::Maximize => "Fenster maximieren",
            Self::Restore => "Fenster wiederherstellen",
            Self::Close => "Fenster schließen",
        }
    }
}

/// One button of the title bar with its sign drawn by hand: the font has no such signs.
fn window_button(ui: &mut egui::Ui, kind: WindowButton) -> egui::Response {
    let size = egui::vec2(WINDOW_BUTTON_WIDTH, TITLE_BAR_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, kind.label()));
    let response = response.on_hover_text(kind.label());
    let close = kind == WindowButton::Close;
    let look = TitleLook::of(ui);
    if response.hovered() {
        let fill = if close { TitleLook::CLOSE_RED } else { look.hover };
        ui.painter().rect_filled(rect, 0.0, fill);
    }
    let color = if close && response.hovered() {
        egui::Color32::WHITE
    } else {
        look.text
    };
    let line = egui::Stroke::new(1.0, color);
    // On the middle of a pixel, so that the thin lines stay sharp.
    let c = egui::pos2(rect.center().x.round() + 0.5, rect.center().y.round() + 0.5);
    let at = |dx: f32, dy: f32| c + egui::vec2(dx, dy);
    let painter = ui.painter();
    match kind {
        WindowButton::Minimize => {
            painter.line_segment([at(-5.0, 0.0), at(5.0, 0.0)], line);
        }
        WindowButton::Maximize => {
            painter.rect_stroke(
                egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0)),
                0.0,
                line,
                egui::StrokeKind::Inside,
            );
        }
        WindowButton::Restore => {
            painter.rect_stroke(
                egui::Rect::from_min_size(at(-5.0, -2.0), egui::vec2(8.0, 8.0)),
                0.0,
                line,
                egui::StrokeKind::Inside,
            );
            painter.line_segment([at(-2.0, -5.0), at(5.0, -5.0)], line);
            painter.line_segment([at(5.0, -5.0), at(5.0, 3.0)], line);
        }
        WindowButton::Close => {
            painter.line_segment([at(-5.0, -5.0), at(5.0, 5.0)], line);
            painter.line_segment([at(-5.0, 5.0), at(5.0, -5.0)], line);
        }
    }
    response
}

impl EvergreenApp {
    /// The title bar the program draws itself, because the one of Windows has no room for a link:
    /// the name at the left, at the right the link to GitHub and then minimize, maximize and close.
    /// Dragging it moves the window, a double click maximizes it.
    pub fn show_title_bar(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, drag) = ui.allocate_exact_size(egui::vec2(width, TITLE_BAR_HEIGHT), egui::Sense::click_and_drag());
        let look = TitleLook::of(ui);
        ui.painter().rect_filled(rect, 0.0, look.background);
        // The icon and the name as Windows shows them: 16 points, 12 from the edge.
        let mut text_left = rect.left() + 12.0;
        if let Some(icon) = title_icon(ui.ctx()) {
            let area = egui::Rect::from_min_size(egui::pos2(text_left, rect.center().y - 8.0), egui::vec2(16.0, 16.0));
            let whole = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(icon.id(), area, whole, egui::Color32::WHITE);
            text_left = area.right() + 8.0;
        }
        ui.painter().text(
            egui::pos2(text_left, rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Evergreen UI",
            egui::FontId::proportional(12.0),
            look.text,
        );
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        // Added after the drag area, so that they are on top of it.
        let ctx = bar.ctx().clone();
        if window_button(&mut bar, WindowButton::Close).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        let middle = if maximized {
            WindowButton::Restore
        } else {
            WindowButton::Maximize
        };
        if window_button(&mut bar, middle).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        if window_button(&mut bar, WindowButton::Minimize).clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        bar.add_space(8.0);
        show_repository_link(&mut bar);
        if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
    }
}

/// A small sign and "GitHub": opens the page of the program in the browser.
fn show_repository_link(ui: &mut egui::Ui) {
    let font = egui::FontId::proportional(12.0);
    let color = TitleLook::of(ui).text;
    let galley = ui.painter().layout_no_wrap("GitHub".into(), font, color);
    let icon = 14.0;
    let size = egui::vec2(icon + 5.0 + galley.size().x + 8.0, galley.size().y.max(icon) + 4.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, "GitHub"));
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Evergreen UI auf GitHub öffnen");
    let tint = if response.hovered() { BLUE } else { color };
    let painter = ui.painter();
    let area = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 4.0, rect.center().y - icon / 2.0),
        egui::vec2(icon, icon),
    );
    repository_icon(painter, area, tint);
    painter.galley(
        egui::pos2(area.right() + 5.0, rect.center().y - galley.size().y / 2.0),
        galley,
        tint,
    );
    if response.clicked() {
        let url = format!("https://github.com/{}", evergreen_core::UPDATE_REPO);
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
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

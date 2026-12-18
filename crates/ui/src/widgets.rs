//! Small drawn things: ribbon buttons and their icons.

use crate::*;

/// A large ribbon button: a drawn icon above its name.
pub(crate) fn ribbon_button(
    ui: &mut egui::Ui,
    label: &str,
    hint: &str,
    icon: fn(&egui::Painter, egui::Rect),
) -> egui::Response {
    let font = egui::FontId::proportional(13.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), egui::Color32::WHITE)
        .size()
        .x;
    let width = (text_width + 24.0).clamp(64.0, 200.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::click());
    let visuals = ui.style().interact(&response);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, 4.0, visuals.weak_bg_fill);
    }
    let middle = egui::pos2(rect.center().x, rect.top() + 18.0);
    icon(
        ui.painter(),
        egui::Rect::from_center_size(middle, egui::vec2(28.0, 22.0)),
    );
    let color = visuals.text_color();
    let text = ui.painter().layout_no_wrap(label.to_string(), font, color);
    let at = egui::pos2(rect.center().x, rect.bottom() - 11.0) - text.size() / 2.0;
    ui.painter().galley(at, text, color);
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response.on_hover_text(hint).on_disabled_hover_text(hint)
}

pub(crate) fn plus_icon(painter: &egui::Painter, area: egui::Rect) {
    minus_icon(painter, area);
    let half = area.height() / 2.0 - 2.0;
    painter.vline(
        area.center().x,
        area.center().y - half..=area.center().y + half,
        egui::Stroke::new(2.0, BLUE),
    );
}

pub(crate) fn minus_icon(painter: &egui::Painter, area: egui::Rect) {
    let half = area.height() / 2.0 - 2.0;
    painter.hline(
        area.center().x - half..=area.center().x + half,
        area.center().y,
        egui::Stroke::new(2.0, BLUE),
    );
}

/// An arrow going round in a circle.
pub(crate) fn reset_icon(painter: &egui::Painter, area: egui::Rect) {
    let line = egui::Stroke::new(1.8, BLUE);
    let (middle, radius) = (area.center(), area.height() / 2.0 - 1.0);
    let at = |turn: f32| middle + radius * egui::vec2(turn.cos(), turn.sin());
    let arc: Vec<egui::Pos2> = (0..=20).map(|i| at(-0.6 + i as f32 * 0.25)).collect();
    painter.add(egui::Shape::line(arc, line));
    let start = at(-0.6);
    painter.line_segment([start, start + egui::vec2(0.5, -5.5)], line);
    painter.line_segment([start, start + egui::vec2(-5.5, -0.5)], line);
}

/// A branch of three dots: the sign of a repository.
pub(crate) fn repository_icon(painter: &egui::Painter, area: egui::Rect, color: egui::Color32) {
    let line = egui::Stroke::new(1.4, color);
    let at = |x: f32, y: f32| egui::pos2(area.left() + area.width() * x, area.top() + area.height() * y);
    let (top, bottom, side) = (at(0.25, 0.14), at(0.25, 0.86), at(0.75, 0.3));
    let fork = at(0.25, 0.62);
    painter.line_segment([top, bottom], line);
    painter.line_segment([side, at(0.75, 0.42)], line);
    painter.line_segment([at(0.75, 0.42), fork], line);
    for dot in [top, bottom, side] {
        painter.circle_filled(dot, 2.2, color);
    }
}

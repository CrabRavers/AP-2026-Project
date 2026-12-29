use eframe::egui;

use crate::model::{Connection, Model};
use crate::ui::UIState;
use crate::ui::areas::custom_area;
use crate::ui::areas::custom_area::AnchorSide;
use crate::ui::config::DEFAULT_AREA_THICKNESS;

fn status_text(model: &Model) -> String {
    match model.connection() {
        Connection::Waiting => "Waiting for the Admiralty...".to_owned(),
        Connection::Disconnected => "Admiralty disconnected: showing the last state".to_owned(),
        Connection::Connected if model.is_paused() => "Paused".to_owned(),
        Connection::Connected => "Running".to_owned(),
    }
}

fn round_text(model: &Model) -> String {
    match model.round_cap() {
        Some(cap) => format!("Round: {}/{cap}", model.round()),
        None => format!("Round: {}", model.round()),
    }
}

pub fn bottom_area(ui: &mut egui::Ui, state: &UIState, model: &Model) {
    custom_area::custom_area(
        ui,
        "bottom_area",
        |ui, _available_space, _win| {
            ui.vertical_centered(|ui| {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    if let Some(notice) = &state.notice {
                        ui.colored_label(egui::Color32::LIGHT_RED, notice);
                    }
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  |  {}",
                            round_text(model),
                            status_text(model)
                        ))
                        .size(15.0)
                        .color(egui::Color32::WHITE),
                    );
                });
            })
        },
        AnchorSide::Bottom,
        DEFAULT_AREA_THICKNESS,
    );
}

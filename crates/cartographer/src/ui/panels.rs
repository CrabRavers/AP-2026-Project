//! Windows that show the log, the Ships, the end screen and a dump.

use common::shared::ShipId;
use eframe::egui;

use crate::model::{Model, describe_letter, describe_report, describe_ship, summarize_outcome};
use crate::ui::config::SHIP_COLORS;
use crate::ui::{LogTab, MapSelection, UIState};

/// How many of the latest rounds the event tab lists.
const EVENT_ROUNDS_SHOWN: usize = 100;

/// The event / letters / ships window.
pub fn log_window(ui: &mut egui::Ui, state: &mut UIState, model: &Model) {
    if !state.show_log {
        return;
    }
    let win = ui.content_rect();
    let mut open = true;
    egui::Window::new("Log")
        .open(&mut open)
        .order(egui::Order::Tooltip)
        .default_size([380.0, 280.0])
        .default_pos(egui::pos2(win.width() - 410.0, win.height() * 0.55))
        .constrain(true)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut state.log_tab, LogTab::Events, "Events");
                ui.selectable_value(&mut state.log_tab, LogTab::Letters, "Letters");
                ui.selectable_value(&mut state.log_tab, LogTab::Ships, "Ships");
            });
            ui.separator();
            match state.log_tab {
                LogTab::Events => events_tab(ui, model),
                LogTab::Letters => letters_tab(ui, model),
                LogTab::Ships => ships_tab(ui, state, model),
            }
        });
    if !open {
        state.show_log = false;
    }
}

fn events_tab(ui: &mut egui::Ui, model: &Model) {
    egui::ScrollArea::vertical()
        .id_salt("events_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            if model.round_events().is_empty() {
                ui.label("Nothing has happened yet");
            }
            for entry in model.round_events().iter().rev().take(EVENT_ROUNDS_SHOWN) {
                ui.strong(format!("Round {}", entry.round));
                for report in &entry.reports {
                    ui.label(describe_report(report));
                }
            }
        });
}

fn letters_tab(ui: &mut egui::Ui, model: &Model) {
    egui::ScrollArea::vertical()
        .id_salt("letters_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            if model.letters().is_empty() {
                ui.label("No letters relayed yet");
            }
            for letter in model.letters().iter().rev() {
                ui.label(format!("R{}: {}", letter.round, describe_letter(letter)));
            }
        });
}

fn ships_tab(ui: &mut egui::Ui, state: &mut UIState, model: &Model) {
    let hull_max = model.params().map(|p| p.hull_strength);
    for (id, status) in model.ships() {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
            let colour = SHIP_COLORS[usize::from(id.0) % SHIP_COLORS.len()];
            ui.painter().circle_filled(rect.center(), 6.0, colour);
            let selected = state.selection == Some(MapSelection::Ship(id));
            let text = format!("{id:?}: {}", describe_ship(status, hull_max));
            if ui.selectable_label(selected, text).clicked() {
                state.selection = Some(MapSelection::Ship(id));
            }
        });
    }
    if model.ships().next().is_none() {
        // they will be always 6
        for id in (0..6).map(ShipId) {
            ui.label(format!("{id:?}: no data yet"));
        }
    }
}

/// The end screen, shown once the game is over.
pub fn end_screen(ui: &mut egui::Ui, state: &mut UIState, model: &Model) {
    let Some(outcome) = model.outcome() else {
        return;
    };
    if state.gameover_dismissed {
        return;
    }
    let summary = summarize_outcome(outcome, model.round());
    let mut open = true;
    egui::Window::new("Game over")
        .open(&mut open)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .order(egui::Order::Tooltip)
        .show(ui, |ui| {
            ui.heading(&summary.headline);
            if !summary.rows.is_empty() {
                ui.add_space(10.0);
                egui::Grid::new("ranking").striped(true).show(ui, |ui| {
                    for title in ["#", "Ship", "Full clues", "Status"] {
                        ui.strong(title);
                    }
                    ui.end_row();
                    for (place, ship, clues, status) in &summary.rows {
                        ui.label(place.to_string());
                        ui.label(format!("{ship:?}"));
                        ui.label(clues.to_string());
                        ui.label(status);
                        ui.end_row();
                    }
                });
            }
        });
    if !open {
        state.gameover_dismissed = true;
    }
}

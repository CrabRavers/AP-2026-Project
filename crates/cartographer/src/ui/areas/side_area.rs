use common::shared::TurnMode;
use eframe::egui;

use crate::actions::Action;
use crate::model::{MAX_DEADLINE_MS, MIN_DEADLINE_MS, Model};
use crate::ui::UIState;
use crate::ui::areas::custom_area;
use crate::ui::areas::custom_area::AnchorSide;
use crate::ui::config::{DEFAULT_AREA_THICKNESS, UPDATE_BUTTON_COLOR};

fn mode_name(mode: TurnMode) -> &'static str {
    match mode {
        TurnMode::Sequential => "Sequential",
        TurnMode::Simultaneous => "Simultaneous",
    }
}

pub fn side_area(ui: &mut egui::Ui, state: &mut UIState, model: &Model, actions: &mut Vec<Action>) {
    custom_area::custom_area(
        ui,
        "side_area",
        |ui, available_space, win| {
            let overlap_zone = win.height() * DEFAULT_AREA_THICKNESS;

            let max_size = egui::vec2(available_space.x, available_space.y - ((overlap_zone) * 2.0));

            ui.add_space(overlap_zone);

            ui.allocate_ui(max_size, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 30.0;

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 20.0;
                        ui.heading("Game Settings");

                        ui.add_sized([available_space.x, 30.0], |ui: &mut egui::Ui| {
                            egui::ComboBox::from_id_salt("mode_input")
                                .selected_text(model.mode().map_or("-", mode_name))
                                .show_ui(ui, |ui| {
                                    for mode in [TurnMode::Sequential, TurnMode::Simultaneous] {
                                        if ui
                                            .selectable_label(model.mode() == Some(mode), mode_name(mode))
                                            .clicked()
                                        {
                                            actions.push(Action::SetMode(mode));
                                        }
                                    }
                                })
                                .response
                        });

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 10.0;
                            let current = model
                                .deadline_ms()
                                .map_or(String::new(), |ms| format!(" (now {ms} ms)"));
                            ui.label(format!("Set Deadline{current}"));
                            ui.horizontal(|ui| {
                                let deadline_input = ui.text_edit_singleline(&mut state.deadline_input);
                                ui.label("Ms");
                                if deadline_input.changed() {
                                    state.deadline_input.retain(|c| c.is_ascii_digit());
                                }
                            });
                            let update_btn = ui.add_sized(
                                [available_space.x / 3.0, 10.0],
                                egui::Button::new("Update").fill(UPDATE_BUTTON_COLOR),
                            );
                            if update_btn.clicked() {
                                match state.deadline_input.parse::<u32>() {
                                    Ok(ms) => actions.push(Action::SetDeadline(ms)),
                                    Err(_) => {
                                        state.notice = Some(format!(
                                            "Deadline must be a number between {MIN_DEADLINE_MS} and {MAX_DEADLINE_MS}"
                                        ));
                                    }
                                }
                            }
                        });

                        ui.checkbox(&mut state.show_log, "Show log");
                    });

                    ui.vertical_centered(|ui| {
                        ui.set_width(available_space.x / 1.33);
                        ui.separator();
                    });

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 12.0;
                        ui.heading("Game Info");
                        let wind = model.wind().map_or("-".to_owned(), |w| format!("blowing to {w:?}"));
                        ui.label(format!("Wind: {wind}"));
                        let treasure = model.treasure().map_or("-".to_owned(), |c| format!("{c:?}"));
                        ui.label(format!("Treasure: {treasure}"));
                    });

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        let dump_btn = ui.add_sized(
                            [available_space.x, 30.0],
                            egui::Button::new("Dump").fill(egui::Color32::BLUE),
                        );
                        if dump_btn.clicked() {
                            actions.push(Action::Dump);
                        }
                    })
                })
            });
        },
        AnchorSide::Left,
        0.3,
    );
}

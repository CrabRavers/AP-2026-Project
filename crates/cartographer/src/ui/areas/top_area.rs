use eframe::egui;

use crate::actions::Action;
use crate::model::{Connection, Model};
use crate::ui::areas::custom_area;
use crate::ui::areas::custom_area::AnchorSide;
use crate::ui::config::{BUTTON_SIZE, DEFAULT_AREA_THICKNESS, INNER_MARGIN, PLAYMODE_BUTTON_COLOR};

pub fn top_area(ui: &mut egui::Ui, model: &Model, actions: &mut Vec<Action>) {
    let total_buttons_width = BUTTON_SIZE[0] * 3.0 + ui.spacing().item_spacing.x * 2.0;
    let connected = model.connection() != Connection::Disconnected;
    custom_area::custom_area(
        ui,
        "top_area",
        |ui, _available_space, _win| {
            ui.add_enabled_ui(connected, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(
                        ((ui.available_width() - INNER_MARGIN * 2.0) - total_buttons_width) / 2.0,
                    );
                    let play_icon =
                        egui::Image::new(egui::include_image!("../../../assets/play.png"))
                            .fit_to_exact_size(egui::vec2(20.0, 20.0));
                    let play_btn = ui.add_sized(
                        BUTTON_SIZE,
                        egui::Button::image(play_icon).fill(PLAYMODE_BUTTON_COLOR),
                    );
                    let pause_icon =
                        egui::Image::new(egui::include_image!("../../../assets/pause.png"))
                            .fit_to_exact_size(egui::vec2(20.0, 20.0));
                    let pause_btn = ui.add_sized(
                        BUTTON_SIZE,
                        egui::Button::image(pause_icon).fill(PLAYMODE_BUTTON_COLOR),
                    );
                    ui.add_enabled_ui(model.is_paused(), |ui| {
                        let step_icon =
                            egui::Image::new(egui::include_image!("../../../assets/step.png"))
                                .fit_to_exact_size(egui::vec2(20.0, 20.0));
                        let step_btn = ui.add_sized(
                            BUTTON_SIZE,
                            egui::Button::image(step_icon).fill(PLAYMODE_BUTTON_COLOR),
                        );
                        if step_btn.clicked() {
                            actions.push(Action::Step);
                        }
                    });

                    if play_btn.clicked() {
                        actions.push(Action::Play);
                    }
                    if pause_btn.clicked() {
                        actions.push(Action::Pause);
                    }
                });
            });
        },
        AnchorSide::Top,
        DEFAULT_AREA_THICKNESS,
    );
}

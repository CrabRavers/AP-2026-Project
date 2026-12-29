use common::geometry::{Cell, Terrain};
use common::views::ShipStatus;
use eframe::egui;

use crate::model::Model;
use crate::ui::config::{
    CELL_RADIUS, CELL_SPACING, CLIFF_COLOR, ISLAND_COLOR, MAP_BG_COLOR, ROCK_COLOR, SELECTION_COLOR, SHIP_COLORS,
    TREASURE_COLOR, WATER_COLOR,
};
use crate::ui::map::hex::hex;
use crate::ui::{MapSelection, UIState};

const SQRT3_2: f32 = 0.866_025_4;

fn terrain_color(t: Terrain) -> egui::Color32 {
    match t {
        Terrain::Clear => WATER_COLOR,
        Terrain::Rock => ROCK_COLOR,
        Terrain::Island(_) => ISLAND_COLOR,
        Terrain::Cliff => CLIFF_COLOR,
    }
}

fn cell_center(cell: Cell, distance: f32) -> egui::Pos2 {
    egui::pos2(
        distance * (cell.q as f32 + cell.r as f32 * 0.5),
        distance * SQRT3_2 * cell.r as f32,
    )
}

pub fn map(ui: &mut egui::Ui, model: &Model, state: &mut UIState) {
    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(MAP_BG_COLOR))
        .show(ui, |ui| {
            let Some(sea) = model.map() else {
                ui.centered_and_justified(|ui| {
                    ui.label("Waiting for the Admiralty...");
                });
                return;
            };

            let radius = sea.radius() as i32;
            let distance = (CELL_RADIUS * SQRT3_2) * 2.0 + CELL_SPACING;
            let map_size = distance * radius as f32 * 2.0;

            let inner_rect = egui::Rect::from_center_size(egui::pos2(0.0, 0.0), egui::vec2(map_size, map_size));

            if state.map.0 == egui::Rect::ZERO {
                state.map.0 = inner_rect;
            }

            let mut reset_map = false;
            let mut scene_rect = state.map.0;

            let response = egui::Scene::new()
                .scroll_zooms(true)
                .zoom_range(0.05..=2.0)
                .show(ui, &mut scene_rect, |ui| {
                    let map_response = ui.allocate_rect(inner_rect, egui::Sense::click()); // only one allocate rect for click
                    let click_pos = if map_response.clicked() {
                        map_response.interact_pointer_pos()
                    } else {
                        None
                    };
                    if map_response.double_clicked() {
                        reset_map = true;
                    }

                    let visible_rect = ui.clip_rect().expand(distance);
                    let mut clicked_cell = None;

                    // ship view
                    let views = if state.ship_view_input {
                        model.ship_views()
                    } else {
                        Default::default()
                    };

                    for row in -radius..=radius {
                        let y = distance * SQRT3_2 * row as f32;
                        if y < visible_rect.min.y || y > visible_rect.max.y {
                            continue;
                        }

                        let q_min = (-radius).max(-radius - row);
                        let q_max = radius.min(radius - row);

                        for q in q_min..=q_max {
                            // calculate position on one row
                            let cell = Cell { q, r: row };
                            let center = cell_center(cell, distance);
                            if center.x < visible_rect.min.x || center.x > visible_rect.max.x {
                                continue;
                            }

                            let terrain = sea.terrain(cell).unwrap_or(Terrain::Clear);
                            let stroke = match views.get(&cell).and_then(|s| s.first()) {
                                Some(id) => egui::Stroke::new(5.0, SHIP_COLORS[usize::from(id.0) % SHIP_COLORS.len()]),
                                None => egui::Stroke::new(2.0, egui::Color32::BLACK),
                            };
                            if hex(
                                ui,
                                center,
                                CELL_RADIUS,
                                terrain_color(terrain),
                                egui::Stroke::new(2.0, egui::Color32::BLACK),
                                click_pos,
                            ) {
                                clicked_cell = Some(cell);
                            }
                        }
                    }
                    if click_pos.is_some() {
                        state.selection = clicked_cell.map(|cell| match model.ship_at(cell) {
                            Some(ship) => MapSelection::Ship(ship),
                            None => MapSelection::Cell(cell),
                        });
                    }

                    let painter = ui.painter();
                    if let Some(treasure) = model.treasure() {
                        draw_treasure(painter, cell_center(treasure, distance));
                    }

                    draw_ships(painter, model, distance);

                    if let Some(cell) = state.selected_cell(model) {
                        hex(
                            ui,
                            cell_center(cell, distance),
                            CELL_RADIUS,
                            egui::Color32::TRANSPARENT,
                            egui::Stroke::new(6.0, SELECTION_COLOR),
                            None,
                        );
                    }
                })
                .response;

            state.map.0 = if response.double_clicked() || reset_map {
                inner_rect
            } else {
                scene_rect
            };
        });
}

fn draw_treasure(painter: &egui::Painter, pos: egui::Pos2) {
    let r = CELL_RADIUS * 0.5;
    let down = egui::vec2(r, r);
    let up = egui::vec2(r, -r);
    for (width, colour) in [(14.0, egui::Color32::BLACK), (8.0, TREASURE_COLOR)] {
        let stroke = egui::Stroke::new(width, colour);
        painter.line_segment([pos - down, pos + down], stroke);
        painter.line_segment([pos - up, pos + up], stroke);
    }
}

fn draw_ships(painter: &egui::Painter, model: &Model, distance: f32) {
    let size = CELL_RADIUS * 0.8;
    for (id, status) in model.ships() {
        let ShipStatus::Afloat { position, .. } = status else {
            continue;
        };
        let c = cell_center(*position, distance);
        let rect = egui::Rect::from_center_size(c, egui::Vec2::splat(size));
        let colour = SHIP_COLORS[usize::from(id.0) % SHIP_COLORS.len()];
        painter.rect(
            rect,
            0.0,
            colour,
            egui::Stroke::new(3.0, egui::Color32::BLACK),
            egui::StrokeKind::Inside,
        );
    }
}

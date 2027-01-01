use std::fmt::Display;

use common::{
    geometry::{Cell, Terrain},
    shared::ShipId,
    views::ShipStatus,
};
use eframe::egui;

use crate::{
    actions::Action,
    model::{AllianceRecord, Model, describe_letter, describe_terrain},
    ui::{
        MapSelection, UIState,
        config::{DEFAULT_AREA_THICKNESS, DEFAULT_INFO_WINDOW_SIZE},
    },
};

pub fn show_window(ui: &mut egui::Ui, state: &mut UIState, model: &Model, actions: &mut Vec<Action>) {
    let title = match state.selection {
        Some(MapSelection::Ship(id)) => format!("Ship {id:?} Information"),
        Some(MapSelection::Cell(cell)) => format!("Cell {cell:?}"),
        None => "No cell selected".to_string(),
    };

    let win = ui.content_rect();

    egui::Window::new(title)
        .collapsible(true)
        .resizable(true)
        .constrain(true)
        .scroll(egui::Vec2b::TRUE)
        .order(egui::Order::Tooltip)
        .default_size(DEFAULT_INFO_WINDOW_SIZE)
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, win.height() * DEFAULT_AREA_THICKNESS])
        .max_size(egui::vec2(win.width() / 2.0, win.height() * 0.7))
        .min_width(250.0)
        .show(ui, |ui| match state.selection {
            Some(MapSelection::Ship(id)) => show_ship_info(ui, model, id, actions),
            Some(MapSelection::Cell(cell)) => show_land_info(ui, model, cell),
            None => ui.close(),
        });
}

fn terrain_name(model: &Model, cell: Cell) -> String {
    model
        .map()
        .and_then(|m| m.terrain(cell))
        .map_or(String::new(), describe_terrain)
}

fn show_land_info(ui: &mut egui::Ui, model: &Model, cell: Cell) {
    general_info(ui, |ui| {
        ui.label(format!("Position: {cell:?}"));
        ui.label(format!("On: {}", terrain_name(model, cell)));
        if let Some(Terrain::Rock) = model.map().and_then(|m| m.terrain(cell)) {
            ui.label("Entering costs half a full hull");
        }
        if model.treasure() == Some(cell) {
            ui.label("The Treasure lies here");
        }
    });
}

fn show_ship_info(ui: &mut egui::Ui, model: &Model, id: ShipId, actions: &mut Vec<Action>) {
    let Some(status) = model.ship(id) else {
        ui.label("No data for this Ship yet");
        return;
    };
    let hull_max = model.params().map(|p| p.hull_strength);

    ship_header(ui, id, status, hull_max, actions);
    ui.add_space(15.0);

    general_info(ui, |ui| match status {
        ShipStatus::Afloat { position, moored, .. } => {
            ui.label(format!("Position: {position:?}"));
            ui.label("Dead: no");
            ui.label(format!("Moored: {}", if *moored { "yes" } else { "no" }));
            ui.label(format!("On: {}", terrain_name(model, *position)));
        }
        ShipStatus::Sunk { sunk_round, .. } => {
            ui.label(format!("Dead: yes, sunk in round {sunk_round}"));
        }
    });
    ui.add_space(15.0);

    section(ui, "Alliances", |ui| {
        let current = match status {
            ShipStatus::Afloat { ally: Some(a), .. } => format!("Ship {}", a.0),
            _ => "none".to_owned(),
        };
        ui.horizontal(|ui| {
            ui.label("Current: ");
            ui.label(current);
        });
        ui.vertical(|ui| {
            ui.label("Past: ");
            ui.add_space(10.0);
            let past: Vec<String> = model
                .alliance_history(id)
                .iter()
                .map(|r| alliance_line(*r, id))
                .collect();
            scroll_area(ui, "ally_scroll", 150.0, &past);
        });
    });
    ui.add_space(15.0);

    if let ShipStatus::Afloat { owned_clues, .. } = status {
        section(ui, "Clues", |ui| {
            let clues: Vec<String> = owned_clues.iter().map(ToString::to_string).collect();
            scroll_area(ui, "clues_scroll", 200.0, &clues);
        });
        ui.add_space(15.0);
    }

    section(ui, "Sent Msg", |ui| {
        let sent: Vec<String> = model
            .letters_sent(id)
            .map(|l| format!("R{}: {}", l.round, describe_letter(l)))
            .collect();
        scroll_area(ui, "sent_scroll", 200.0, &sent);
    });
    ui.add_space(15.0);

    section(ui, "Received Msg", |ui| {
        let received: Vec<String> = model
            .letters_received(id)
            .map(|l| format!("R{}: {}", l.round, describe_letter(l)))
            .collect();
        scroll_area(ui, "recv_scroll", 200.0, &received);
    });
}

fn ship_header(ui: &mut egui::Ui, id: ShipId, status: &ShipStatus, hull_max: Option<u32>, actions: &mut Vec<Action>) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new(egui::include_image!("../../../assets/ship.png"))
                    .fit_to_exact_size(egui::vec2(50.0, 50.0)),
            );
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(format!("{id:?}"));
                    ui.add_space(5.0);
                    ui.label(format!("ID: {}", id.0));
                });
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| match status {
                    ShipStatus::Afloat { hull, owned_clues, .. } => {
                        let health = hull_max.map_or(hull.to_string(), |m| format!("{hull}/{m}"));
                        ui.label(format!("Health: {health}"));
                        ui.add_space(5.0);
                        ui.label(format!("Clues: {}", owned_clues.len()));
                    }
                    ShipStatus::Sunk {
                        full_strength_clues_at_sinking,
                        ..
                    } => {
                        ui.label("Health: 0");
                        ui.add_space(5.0);
                        ui.label(format!("Full clues: {full_strength_clues_at_sinking}"));
                    }
                });
            });
        });
        ui.with_layout(
            egui::Layout::top_down(egui::Align::Center).with_cross_justify(true),
            |ui| {
                if matches!(status, ShipStatus::Afloat { .. }) && ui.button("Expire turn").clicked() {
                    actions.push(Action::ExpireTurn(id));
                }
            },
        );
    });
}

fn alliance_line(record: AllianceRecord, me: ShipId) -> String {
    match (record.formed, record.broken_by) {
        (true, _) => format!("R{}: allied with {:?}", record.round, record.with),
        (false, Some(by)) if by == me => format!("R{}: broke with {:?}", record.round, record.with),
        (false, _) => format!("R{}: {:?} broke the alliance", record.round, record.with),
    }
}

fn general_info(ui: &mut egui::Ui, add_content: impl FnOnce(&mut egui::Ui)) {
    section(ui, "General Info", |ui| {
        ui.set_width(ui.available_width());
        add_content(ui);
    });
}

fn section(ui: &mut egui::Ui, title: &str, add_content: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        ui.heading(title);
        ui.add_space(10.0);
        ui.group(|ui| {
            add_content(ui);
        });
    });
}

fn scroll_area<T: Display>(ui: &mut egui::Ui, id: &str, max_height: f32, items: &[T]) {
    let inner_wheel = ui.input(|i| i.modifiers.alt); // optional: wheel only with Alt

    let mut source =
        egui::containers::scroll_area::ScrollSource::DRAG | egui::containers::scroll_area::ScrollSource::SCROLL_BAR;
    if inner_wheel {
        source |= egui::containers::scroll_area::ScrollSource::MOUSE_WHEEL;
    }

    let scrollarea = ui.allocate_ui(egui::vec2(ui.available_width(), max_height), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink(true)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .max_height(f32::INFINITY)
            .scroll_source(source)
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    if items.is_empty() {
                        ui.label("none");
                    }
                    for i in items {
                        ui.label(i.to_string());
                    }
                });
            });
    });
    if ui.rect_contains_pointer(scrollarea.response.rect) && inner_wheel {
        ui.input_mut(|i| {
            i.smooth_scroll_delta = egui::Vec2::ZERO;
        });
    }
}

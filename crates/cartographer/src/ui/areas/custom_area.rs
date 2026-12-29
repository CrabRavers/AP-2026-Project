use eframe::egui;

use crate::ui::config::{GRADIENT_END, GRADIENT_START, INNER_MARGIN};

pub enum AnchorSide {
    Top,
    Bottom,
    Left,
}

pub fn custom_area<R>(
    ui: &mut egui::Ui,
    id: &str,
    add_contents: impl FnOnce(&mut egui::Ui, &egui::Vec2, &egui::Rect) -> R,
    anchor: AnchorSide,
    thickness_multiplier: f32,
) -> R {
    let win = ui.content_rect();
    let area_thickness: f32 = win.height() * thickness_multiplier;

    let pos: egui::Pos2;
    let area_size: [f32; 2];

    match anchor {
        AnchorSide::Top => {
            pos = egui::Pos2 { x: 0.0, y: 0.0 };
            area_size = [win.width(), area_thickness];
        }
        AnchorSide::Bottom => {
            pos = egui::Pos2 {
                x: 0.0,
                y: win.height(),
            };
            area_size = [win.width(), area_thickness];
        }
        AnchorSide::Left => {
            pos = egui::Pos2 { x: 0.0, y: 0.0 };
            area_size = [area_thickness, win.height()];
        }
    }

    let available_space = egui::vec2(
        area_size[0] - INNER_MARGIN * 2.0,
        area_size[1] - INNER_MARGIN * 2.0,
    );

    let out = egui::Area::new(egui::Id::unique(id))
        .fixed_pos(pos)
        .order(egui::Order::Foreground)
        .show(ui, |ui| {
            let inner = egui::Frame::NONE.inner_margin(INNER_MARGIN).show(ui, |ui| {
                ui.set_width(area_size[0]);
                ui.set_height(area_size[1]);
                add_contents(ui, &available_space, &win)
            });
            inner
        });
    let rect = out.response.rect;
    let mut mesh = egui::Mesh::default();

    mesh.colored_vertex(rect.left_top(), GRADIENT_END);
    mesh.colored_vertex(rect.right_top(), GRADIENT_END);
    mesh.colored_vertex(rect.left_bottom(), GRADIENT_END);
    mesh.colored_vertex(rect.right_bottom(), GRADIENT_END);

    match anchor {
        AnchorSide::Top => {
            mesh.vertices[0].color = GRADIENT_START;
            mesh.vertices[1].color = GRADIENT_START;
        }
        AnchorSide::Bottom => {
            mesh.vertices[2].color = GRADIENT_START;
            mesh.vertices[3].color = GRADIENT_START;
        }
        AnchorSide::Left => {
            mesh.vertices[0].color = GRADIENT_START;
            mesh.vertices[2].color = GRADIENT_START;
        }
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::unique((id, "bg")),
    ))
    .add(egui::Shape::mesh(mesh));

    out.inner.inner
}

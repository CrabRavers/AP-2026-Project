use eframe::egui;

fn hex_vertices(center: egui::Pos2, radius: f32) -> [egui::Pos2; 6] {
    std::array::from_fn(|i| {
        #[allow(clippy::cast_possible_truncation)]
        let i_f32 = f32::from(i as u8);
        let angle_rad = (60.0 * i_f32 - 30.0).to_radians();
        egui::Pos2::new(center.x + radius * angle_rad.cos(), center.y + radius * angle_rad.sin())
    })
}

fn point_in_hex(point: egui::Pos2, vertices: &[egui::Pos2]) -> bool {
    let mut inside = false;
    let mut j = vertices.len() - 1;
    for i in 0..vertices.len() {
        let vi = vertices[i];
        let vj = vertices[j];
        if ((vi.y > point.y) != (vj.y > point.y)) && (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn hex(
    ui: &egui::Ui,
    center: egui::Pos2,
    radius: f32,
    fill: egui::Color32,
    stroke: egui::Stroke,
    click_pos: Option<egui::Pos2>,
) -> bool {
    let vertices = hex_vertices(center, radius);
    let rect = egui::Rect::from_points(&vertices);

    if ui.is_rect_visible(rect) {
        ui.painter()
            .add(egui::Shape::convex_polygon(vertices.to_vec(), fill, stroke));
    }

    if let Some(pos) = click_pos
        && pos.distance_sq(center) <= radius * radius
    {
        return point_in_hex(pos, &vertices);
    }

    false
}

bene, allora io ho implementato anche la mappa con un metodo per disegnare gli esagoni e uno per capire se il puntatore è sopra uno di questi e l'utente ci ha cliccato, utilizzanfo un allocate_rect e andando ad effettuare il controllo con questa logica ```rust fn point_in_hex(point: egui::Pos2, vertices: &[egui::Pos2]) -> bool {
    let mut inside = false;
    let mut j = vertices.len() - 1;
    for i in 0..vertices.len() {
        let vi = vertices[i];
        let vj = vertices[j];
        if ((vi.y > point.y) != (vj.y > point.y))
            && (point.x < (vj.x - vi.x) * (point.y - vi.y) / (vj.y - vi.y) + vi.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}``` successivamente vado a creare la mia mappa di esagoni in questo modo ```rustlet distance = (100.0 * 3.0_f32.sqrt() / 2.0) * 2.0 + 20.0;
    let bottom = egui::pos2(-1.0, 0.0) * distance * (radius) as f32;

    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgb(30, 40, 60)))
        .show(ui, |ui| {
            let mut inner_rect = egui::Rect::NAN;
            let response = egui::Scene::new()
                .scroll_zooms(true)
                .zoom_range(0.1..=2.0)
                .show(ui, &mut state.map.0, |ui| {
                    for col in (0..=radius - 1).rev() {
                        let mut start_offset = bottom
                            + (egui::vec2(0.5, -3.0_f32.sqrt() / 2.0) * distance * col as f32);
                        for i in 0..=(radius * 2) - 2 - col {
                            if hex(
                                ui,
                                start_offset + egui::vec2(1.0, 0.0) * distance * i as f32,
                                100.0,
                            ) {
                                state.cell_selection = Some(Hex {
                                    land_type: "s".to_owned(),
                                    ship: Some(i),
                                })
                            }
                        }
                        start_offset.y = -start_offset.y;
                        for i in 0..=(radius * 2) - 2 - col {
                            if hex(
                                ui,
                                start_offset + egui::vec2(1.0, 0.0) * distance * i as f32,
                                100.0,
                            ) {
                                state.cell_selection = Some(Hex {
                                    land_type: "s".to_owned(),
                                    ship: Some(i),
                                })
                            }
                        }
                    }

                    inner_rect = ui.min_rect();
                })
                .response;

            if response.double_clicked() {
                state.map.0 = inner_rect;
            }
        }); ``` funziona bene con raggi piccoli tipo 8 o 20 ma appena ne metto 80 o di più la gui diventa inutilizzabile perchè ci sono troppi esagoni. il mio obiettivo sarebbe quello di avere una mappa che funzioni fluidamente con raggi di dimensione 200-500. come posso ottimizzare?

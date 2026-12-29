use eframe::egui;

pub fn apply_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.all_styles_mut(|style| {
        style.spacing.scroll.floating = true;
        style.spacing.window_margin = egui::Margin::same(10);
    });
}

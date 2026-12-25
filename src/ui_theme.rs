use eframe::egui::{self, Color32 as C, RichText, Ui};
pub const BG: C = C::from_rgb(17, 19, 24);
pub const SURFACE: C = C::from_rgb(27, 32, 41);
pub const RAISED: C = C::from_rgb(37, 44, 56);
pub const PRIMARY: C = C::from_rgb(37, 99, 235);
pub const OK: C = C::from_rgb(22, 163, 74);
pub const WARN: C = C::from_rgb(217, 119, 6);
pub const ERROR: C = C::from_rgb(220, 38, 38);
pub const TEXT: C = C::from_rgb(243, 244, 246);
pub const SECONDARY: C = C::from_rgb(156, 163, 175);
pub const BORDER: C = C::from_rgb(48, 55, 68);
pub fn severity(s: &str) -> C {
    match s {
        "ERROR" => ERROR,
        "WARNING" => WARN,
        "SUCCESS" => OK,
        "DEBUG" => SECONDARY,
        _ => C::from_rgb(100, 166, 255),
    }
}
pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.selection.bg_fill = PRIMARY;
    v.window_corner_radius = 10.into();
    if dark {
        v.panel_fill = SURFACE;
        v.window_fill = SURFACE;
        v.extreme_bg_color = BG;
        v.faint_bg_color = RAISED;
        v.override_text_color = Some(TEXT);
        v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1., BORDER);
        v.widgets.inactive.weak_bg_fill = RAISED;
        v.widgets.hovered.weak_bg_fill = BORDER;
        v.widgets.active.weak_bg_fill = PRIMARY;
        v.hyperlink_color = severity("INFO");
    }
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.interact_size.y = 36.;
        s.spacing.button_padding = egui::vec2(12., 7.);
        s.spacing.item_spacing = egui::vec2(10., 8.);
        for t in [
            egui::TextStyle::Button,
            egui::TextStyle::Body,
            egui::TextStyle::Monospace,
        ] {
            if let Some(f) = s.text_styles.get_mut(&t) {
                f.size = 13.5;
            }
        }
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Heading) {
            f.size = 20.;
        }
    });
}
pub fn section(ui: &mut Ui, name: &str) {
    ui.add_space(6.);
    ui.label(RichText::new(name).strong().size(16.));
}
pub fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(ui.visuals().panel_fill)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(10)
        .inner_margin(14)
        .show(ui, body);
}

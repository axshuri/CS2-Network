use eframe::egui::{self, Color32 as C, RichText, Ui};
pub const BG: C = C::from_rgb(10, 17, 31);
pub const SURFACE: C = C::from_rgb(19, 31, 51);
pub const RAISED: C = C::from_rgb(31, 47, 72);
pub const PRIMARY: C = C::from_rgb(28, 86, 185);
pub const OK: C = C::from_rgb(83, 220, 173);
pub const WARN: C = C::from_rgb(255, 194, 91);
pub const ERROR: C = C::from_rgb(255, 132, 144);
pub const TEXT: C = C::from_rgb(243, 244, 246);
pub const SECONDARY: C = C::from_rgb(176, 193, 217);
pub const BORDER: C = C::from_rgb(54, 72, 98);
pub fn severity(s: &str) -> C {
    match s {
        "ERROR" => ERROR,
        "WARNING" => WARN,
        "SUCCESS" => OK,
        "DEBUG" => SECONDARY,
        _ => C::from_rgb(100, 166, 255),
    }
}
pub fn status_color(ui: &Ui, level: &str) -> C {
    if ui.visuals().dark_mode {
        return severity(level);
    }
    match level {
        "ERROR" => C::from_rgb(161, 26, 53),
        "SUCCESS" => C::from_rgb(0, 100, 68),
        "WARNING" => C::from_rgb(135, 72, 0),
        "DEBUG" => C::from_rgb(67, 83, 106),
        _ => PRIMARY,
    }
}
pub fn apply(ctx: &egui::Context, dark: bool) {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.selection.bg_fill = if dark {
        PRIMARY
    } else {
        C::from_rgb(204, 226, 255)
    };
    v.selection.stroke = egui::Stroke::new(1.5, if dark { TEXT } else { PRIMARY });
    if !dark {
        v.panel_fill = C::WHITE;
        v.window_fill = C::from_rgb(240, 245, 251);
        v.override_text_color = Some(BG);
        v.hyperlink_color = PRIMARY;
    }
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
        s.spacing.interact_size.y = 38.;
        s.spacing.button_padding = egui::vec2(12., 7.);
        s.spacing.item_spacing = egui::vec2(10., 8.);
        for t in [
            egui::TextStyle::Button,
            egui::TextStyle::Body,
            egui::TextStyle::Monospace,
        ] {
            if let Some(f) = s.text_styles.get_mut(&t) {
                f.size = 15.0;
            }
        }
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Heading) {
            f.size = 22.;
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

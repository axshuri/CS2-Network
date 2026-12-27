use eframe::egui::{self, Color32 as C, RichText, Ui};
pub const BG: C = C::from_rgb(16, 19, 23);
pub const SURFACE: C = C::from_rgb(25, 29, 35);
pub const RAISED: C = C::from_rgb(39, 45, 53);
pub const PRIMARY: C = C::from_rgb(0, 111, 92);
pub const OK: C = C::from_rgb(83, 220, 173);
pub const WARN: C = C::from_rgb(255, 194, 91);
pub const ERROR: C = C::from_rgb(255, 132, 144);
pub const TEXT: C = C::from_rgb(243, 244, 246);
pub const SECONDARY: C = C::from_rgb(173, 185, 195);
pub const BORDER: C = C::from_rgb(55, 64, 74);
pub fn severity(s: &str) -> C {
    match s {
        "ERROR" => ERROR,
        "WARNING" => WARN,
        "SUCCESS" => OK,
        "DEBUG" => SECONDARY,
        _ => C::from_rgb(97, 226, 195),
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
        C::from_rgb(194, 238, 225)
    };
    v.selection.stroke = egui::Stroke::new(1.5, if dark { TEXT } else { PRIMARY });
    if !dark {
        v.panel_fill = C::WHITE;
        v.window_fill = C::from_rgb(241, 245, 246);
        v.override_text_color = Some(BG);
        v.hyperlink_color = PRIMARY;
    }
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, if dark { OK } else { PRIMARY });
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
        s.spacing.interact_size.y = 33.;
        s.spacing.button_padding = egui::vec2(12., 6.);
        s.spacing.item_spacing = egui::vec2(9., 7.);
        for t in [
            egui::TextStyle::Button,
            egui::TextStyle::Body,
            egui::TextStyle::Monospace,
        ] {
            if let Some(f) = s.text_styles.get_mut(&t) {
                f.size = 14.5;
            }
        }
        if let Some(f) = s.text_styles.get_mut(&egui::TextStyle::Heading) {
            f.size = 24.;
        }
    });
}
pub fn section(ui: &mut Ui, name: &str) {
    ui.add_space(6.);
    ui.label(RichText::new(name).strong().size(16.));
}
pub fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    surface(ui).show(ui, body);
}
pub fn primary(label: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(label).color(C::WHITE).strong())
        .fill(PRIMARY)
        .min_size(egui::vec2(0., 38.))
}
pub fn surface(ui: &Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(ui.visuals().panel_fill)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(10)
        .inner_margin(14)
}

pub fn navigation(ui: &mut Ui, index: usize, label: &str, selected: bool, compact: bool) -> bool {
    let accent = ui.visuals().hyperlink_color;
    let response = ui.add_sized(
        [ui.available_width(), 38.],
        egui::Button::new("").frame(selected).selected(selected),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let rect = response.rect;
    let ink = if selected {
        if ui.visuals().dark_mode {
            TEXT
        } else {
            PRIMARY
        }
    } else {
        ui.visuals().text_color()
    };
    let center = egui::pos2(
        if compact {
            rect.center().x
        } else {
            rect.left() + 20.
        },
        rect.center().y,
    );
    let painter = ui.painter();
    let stroke = egui::Stroke::new(1.65, ink);
    let at = |x: f32, y: f32| center + egui::vec2(x, y);
    let line = |x, y, a, b| {
        painter.line_segment([at(x, y), at(a, b)], stroke);
    };
    let circle = |x, y, r| {
        painter.circle_stroke(at(x, y), r, stroke);
    };
    match index {
        0 => {
            for x in [-5., 4.] {
                for y in [-5., 4.] {
                    painter.rect_stroke(
                        egui::Rect::from_center_size(at(x, y), egui::vec2(6., 6.)),
                        1,
                        stroke,
                        egui::StrokeKind::Middle,
                    );
                }
            }
        }
        1 => {
            circle(-2., -2., 5.5);
            line(2., 2., 8., 8.);
        }
        2 => {
            circle(-6., 5., 2.);
            circle(6., -5., 2.);
            line(-4., 5., 0., 5.);
            line(0., 5., 0., -5.);
            line(0., -5., 4., -5.);
        }
        3 => {
            circle(0., 0., 8.);
            line(-8., 0., 8., 0.);
            painter.add(egui::Shape::ellipse_stroke(
                center,
                egui::vec2(3., 8.),
                stroke,
            ));
        }
        4 => {
            for i in [-1., 1.] {
                line(-7. * i, 4. * i, 7. * i, 4. * i);
                line(4. * i, i, 7. * i, 4. * i);
                line(4. * i, 7. * i, 7. * i, 4. * i);
            }
        }
        5 => {
            painter.add(egui::Shape::closed_line(
                vec![
                    at(0., -8.),
                    at(7., -5.),
                    at(6., 3.),
                    at(0., 9.),
                    at(-6., 3.),
                    at(-7., -5.),
                ],
                stroke,
            ));
        }
        6 => {
            circle(0., 0., 8.);
            line(0., -5., 0., 0.);
            line(0., 0., 4., 2.);
        }
        7 => {
            for (x, y) in [(-3., -5.), (4., 0.), (-1., 5.)] {
                line(-8., y, x - 2., y);
                circle(x, y, 1.8);
                line(x + 2., y, 8., y);
            }
        }
        _ => {
            line(-9., 0., -5., 0.);
            line(-5., 0., -2., -7.);
            line(-2., -7., 2., 7.);
            line(2., 7., 5., 0.);
            line(5., 0., 9., 0.);
        }
    }
    if !compact {
        painter.text(
            at(20., 0.),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(14.5),
            ink,
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            5,
            egui::Stroke::new(2., accent),
            egui::StrokeKind::Inside,
        );
    }
    response
        .on_hover_text(format!("{label}   Alt+{}", index + 1))
        .clicked()
}

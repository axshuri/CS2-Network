use crate::{
    geoip_service::Service,
    ip_classifier::{classify, Kind},
    route::{Hop, Route},
    ui_theme as theme,
};
use eframe::egui::{self, RichText, Ui};
use egui_plot::{Plot, Points};
use std::net::IpAddr;
fn number(v: Option<f64>) -> String {
    v.map_or("—".into(), |x| format!("{x:.1}"))
}
fn copy(ui: &mut Ui, s: &str) {
    if ui
        .small_button(s)
        .on_hover_text("Copy to clipboard")
        .clicked()
    {
        ui.ctx().copy_text(s.to_string())
    }
}
fn row(ui: &mut Ui, r: &Route, h: &Hop, ip: Option<IpAddr>, geo: &Service) {
    let kind = ip.map(classify);
    let endpoint = ip == Some(r.ip) && h.reached();
    let tint = if endpoint {
        theme::status_color(ui, "SUCCESS")
    } else if ip.is_none() {
        theme::status_color(ui, "WARNING")
    } else if kind.is_some_and(Kind::eligible) {
        theme::status_color(ui, "INFO")
    } else {
        theme::status_color(ui, "DEBUG")
    };
    let metadata = ip
        .and_then(|a| geo.results.get(&a))
        .and_then(|v| v.as_ref().ok());
    ui.colored_label(tint, h.ttl.to_string());
    if let Some(a) = ip {
        copy(ui, &a.to_string())
    } else {
        ui.weak("—");
    }
    let host = ip.and_then(|a| {
        h.names
            .iter()
            .find_map(|s| s.strip_prefix(&format!("{a} ")))
    });
    if let Some(host) = host {
        copy(ui, host)
    } else {
        ui.weak("—");
    }
    let mut label = kind.map_or("Unknown", Kind::label).to_owned();
    if ip.is_some() && ip == r.gateway {
        label.push_str(" · Local gateway")
    }
    ui.colored_label(tint,label).on_hover_text("A private address can belong to any internal network. Its operator and country cannot be inferred.");
    if let Some(tex) = metadata.and_then(|m| geo.icons.get(&m.code)) {
        ui.image((tex.id(), egui::vec2(22., 22. * tex.aspect_ratio().recip())));
    } else if let Some(code) = metadata.map(|m| &m.code).filter(|s| !s.is_empty()) {
        ui.monospace(code);
    } else {
        ui.weak("◇");
    }
    let location = metadata
        .map(|m| {
            [m.country.as_str(), m.region.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" / ")
        })
        .unwrap_or_default();
    ui.label(if location.is_empty() {
        "Unknown".into()
    } else {
        format!("~ {location}")
    });
    let network = metadata
        .map(|m| {
            format!(
                "{} {}",
                m.network.asn,
                if m.network.isp.is_empty() {
                    &m.network.organization
                } else {
                    &m.network.isp
                }
            )
        })
        .unwrap_or_default();
    ui.label(if network.trim().is_empty() {
        "—"
    } else {
        network.trim()
    });
    let times: Vec<_> = h
        .samples
        .iter()
        .filter(|s| s.from == ip && ip.is_some())
        .filter_map(|s| s.ms)
        .collect();
    ui.monospace(number(times.iter().copied().reduce(f64::min)));
    ui.monospace(number(
        (!times.is_empty()).then(|| times.iter().sum::<f64>() / times.len() as f64),
    ));
    ui.monospace(number(times.iter().copied().reduce(f64::max)));
    let miss = if endpoint {
        100. * (1.
            - h.samples.iter().filter(|s| s.reached).count() as f64 / h.samples.len().max(1) as f64)
    } else {
        h.missing()
    };
    ui.add(egui::ProgressBar::new((miss/100.) as f32).desired_width(96.).fill(theme::WARN).text(format!("{miss:.0}% {}",if endpoint{"target"}else{"TTL"}))).on_hover_text("Failed or unanswered attempts. Intermediate nonresponse is measured across this TTL, not per address.");
    let warning = miss > 0. && r.hops.iter().any(|v| v.ttl > h.ttl && v.missing() < miss);
    let status = if endpoint {
        "Destination"
    } else if warning {
        "Possible filtering"
    } else if ip.is_none() {
        "No responder"
    } else if times.is_empty() {
        "No RTT"
    } else {
        "Reply"
    };
    ui.colored_label(tint, status);
    ui.end_row();
}
pub fn draw(ui: &mut Ui, r: &Route, geo: &Service) {
    theme::section(ui, "Route evidence");
    ui.label(&r.interface);
    ui.strong(r.summary());
    ui.weak("RTT in ms. TTL nonresponse includes errors and filtering. Target loss is shown only when the destination replied. Locations are approximate.");
    let points: Vec<[f64; 2]> = r
        .hops
        .iter()
        .filter_map(|h| h.stats().map(|s| [h.ttl as f64, s.avg]))
        .collect();
    if !points.is_empty() {
        Plot::new("hop-rtt")
            .height(140.)
            .include_y(0.)
            .x_axis_label("Probe TTL")
            .y_axis_label("Mean ms")
            .show(ui, |p| {
                p.points(
                    Points::new(points)
                        .color(theme::severity("INFO"))
                        .radius(4.),
                )
            });
    }
    egui::ScrollArea::horizontal()
        .id_salt("network-table")
        .show(ui, |ui| {
            egui::Grid::new("hop-grid")
                .striped(true)
                .spacing([14., 6.])
                .show(ui, |ui| {
                    for label in [
                        "Hop",
                        "IP address",
                        "Hostname",
                        "Network class",
                        "Flag",
                        "Country / Region",
                        "ISP / ASN",
                        "Min",
                        "Avg",
                        "Max",
                        "Loss / misses",
                        "Status",
                    ] {
                        ui.strong(label);
                    }
                    ui.end_row();
                    for h in &r.hops {
                        let ips = h.addresses();
                        if ips.is_empty() {
                            row(ui, r, h, None, geo)
                        } else {
                            for a in ips {
                                row(ui, r, h, Some(a), geo)
                            }
                        }
                    }
                });
        });
    theme::section(ui, "Hop details");
    for h in &r.hops {
        let ips = h.addresses();
        let descriptions = ips
            .iter()
            .map(|ip| format!("{ip} · {}", geo.status(*ip)))
            .collect::<Vec<_>>()
            .join("  /  ");
        let label = format!(
            "TTL {:02}   {}   ·   {}/{} timed replies",
            h.ttl,
            descriptions,
            h.stats().map_or(0, |s| s.count),
            h.samples.len()
        );
        egui::CollapsingHeader::new(RichText::new(label).monospace())
            .id_salt(h.ttl)
            .show(ui, |ui| {
                for ip in ips {
                    if let Some(Ok(m)) = geo.results.get(&ip) {
                        ui.label(format!(
                            "Approximate · {} · {} · {} · {} · {:?}",
                            m.source, m.time, m.city, m.country, m.coordinates
                        ));
                        let n = &m.network;
                        for (key, value) in [
                            ("ASN", &n.asn),
                            ("Organization", &n.organization),
                            ("ISP", &n.isp),
                            ("Prefix", &n.prefix),
                            ("Registry", &n.registry),
                        ] {
                            if !value.is_empty() {
                                ui.label(format!("{key} · {value}"));
                            }
                        }
                    }
                    if classify(ip).eligible()
                        && geo.provider != crate::geoip_service::Provider::Off
                    {
                        ui.hyperlink_to(
                            "Open public registry (RDAP)",
                            format!("https://rdap.org/ip/{ip}"),
                        );
                    }
                }
                for s in &h.samples {
                    ui.monospace(format!(
                        "{}  {}  {}  {} ms",
                        s.time,
                        s.from.map_or("—".into(), |a| a.to_string()),
                        s.status,
                        number(s.ms)
                    ));
                }
            });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_old_history_and_empty_hop() {
        let r:Route=serde_json::from_value(serde_json::json!({"config":crate::route::Config::default(),"interface":"test","time":"test","duration_ms":0,"ip":"192.0.2.1","hops":[{"ttl":1,"names":[],"samples":[{"time":"test","from":null,"ms":null,"status":"timeout","reached":false}]},{"ttl":2,"names":[],"samples":[{"time":"test","from":"192.0.2.1","ms":12.0,"status":"echo","reached":true}]}]})).unwrap();
        assert!(r.gateway.is_none());
        assert_eq!(number(None), "—");
        let geo = Service::new(
            crate::activity_logger::Logger::memory(),
            crate::geoip_service::Provider::Off,
        );
        let context = egui::Context::default();
        for (w, h) in [(1280., 720.), (1366., 768.), (1600., 900.), (1920., 1080.)] {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w, h),
                )),
                ..Default::default()
            };
            let out = context.run(input, |ctx| {
                theme::apply(ctx, true);
                egui::CentralPanel::default().show(ctx, |ui| draw(ui, &r, &geo));
            });
            assert!(!out.shapes.is_empty());
        }
    }
}

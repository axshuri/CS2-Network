use crate::{dns, store::Report, ui_theme as style};
use eframe::egui::Ui;
pub fn context(ui: &mut Ui, history: &[(i64, Report)], active: Option<usize>) {
    style::card(ui, |ui| {
        ui.set_min_width((ui.available_width() - 2.).max(200.));
        ui.horizontal_wrapped(|ui| {
            ui.strong("Firewall");
            ui.label(active.map_or("Awaiting inspection".into(), |n| {
                format!("{n} tracked rules enabled at last inspection")
            }));
        });
        ui.separator();
        ui.strong("Latest DNS benchmark");
        if let Some((_, r)) = history.iter().find(|(_, r)| !r.dns.is_empty()) {
            ui.label(format!("{} · {}", r.title, dns::comparison(&r.dns).0));
            ui.collapsing("Resolver timing", |ui| {
                for row in dns::provider_stats(&r.dns) {
                    ui.monospace(row);
                }
            });
        } else {
            ui.weak("Benchmark a hostname in DNS Lab to compare resolver responses.");
        }
        ui.separator();
        ui.strong("Recent route changes");
        let mut routes = history.iter().flat_map(|(_, r)| r.routes.iter());
        if let Some(current) = routes.next() {
            if let Some(old) = routes.find(|old| {
                old.ip == current.ip
                    && old.config.mode == current.config.mode
                    && old.config.port == current.config.port
            }) {
                let mut changed = 0;
                let mut comparable = 0;
                for (a, b) in old.hops.iter().zip(&current.hops) {
                    if a.ttl == b.ttl && !a.addresses().is_empty() && !b.addresses().is_empty() {
                        comparable += 1;
                        if a.addresses() != b.addresses() {
                            changed += 1
                        }
                    }
                }
                ui.label(format!(
                    "{} · {changed} changed responder sets across {comparable} comparable TTLs",
                    current.ip
                ));
            } else {
                ui.weak("Repeat a route to compare observed addresses.");
            }
        } else {
            ui.weak("No saved route measurements.");
        }
    });
}

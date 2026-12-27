use crate::{
    activity_logger::{Logger, Viewer},
    dashboard_components,
    geoip_service::{Provider, Service},
    progress_manager::{self as pm, Operation},
    route_analyzer_ui, ui_theme as theme,
};
use crate::{
    compare,
    discovery::{self, Endpoint},
    dns::{self, Profile, Transport},
    export,
    firewall::{self, Action, Plan, Rule},
    route::{self, Config, Mode, Route},
    store::{self, Report},
};
use anyhow::{ensure, Context, Result};
use eframe::egui::{self, Color32, RichText, Ui};
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
    sync::mpsc::{self, Receiver},
    time::Duration,
};
const PAGES: [&str; 9] = [
    "Dashboard",
    "Server Explorer",
    "Route Analyzer",
    "DNS Lab",
    "Route Comparison",
    "Firewall Manager",
    "Test History",
    "Settings",
    "Activity Logs",
];

type Presets = BTreeMap<String, BTreeSet<String>>;
enum Event {
    Loaded(Vec<(i64, Report)>, Vec<Endpoint>, String),
    Checked(i64, Report, String, Vec<Endpoint>),
    Stored(i64, Report),
    Exported(String),
    Refresh(String, Vec<Endpoint>),
    Inventory(Vec<(Rule, String)>),
}
pub struct App {
    db: Connection,
    log: Logger,
    viewer: Viewer,
    operation: Option<Operation>,
    geo: Service,
    retention: usize,
    inspected: bool,
    confirm_preset: Option<String>,
    remove_profile: Option<usize>,
    overwrite: bool,
    confirm_retention: bool,
    page: usize,
    status: String,
    pending: Option<Receiver<Result<Event>>>,
    scope: crate::relay_summary::Scope,
    vpn: bool,
    dark: bool,
    rows: Vec<Endpoint>,
    latest: String,
    search: String,
    continent: String,
    family: usize,
    selected: BTreeSet<String>,
    presets: Presets,
    preset: String,
    inventory: Vec<(Rule, String)>,
    plan: Option<Plan>,
    ip: String,
    config: Config,
    tcp_confirmed: bool,
    profiles: Vec<Profile>,
    host: String,
    reports: Vec<(i64, Report)>,
    show: i64,
    left: (i64, usize),
    right: (i64, usize),
    delete: Option<i64>,
}
impl App {
    pub fn new() -> Result<Self> {
        let db = store::open()?;
        let reports: Vec<(i64, Report)> = vec![];
        let retention = store::get(&db, "activity-limit")?.unwrap_or(1000);
        let log = Logger::new(retention);
        let mut app = Self {
            geo: Service::new(
                log.clone(),
                store::get(&db, "geo-provider")?.unwrap_or_default(),
            ),
            log,
            operation: None,
            viewer: Viewer::default(),
            retention,
            inspected: false,
            confirm_preset: None,
            remove_profile: None,
            overwrite: false,
            confirm_retention: false,
            page: 0,
            status: "Ready · no live test in progress".into(),
            pending: None,
            scope: Default::default(),
            vpn: store::get(&db, "vpn-layout")?.unwrap_or(false),
            dark: store::get(&db, "dark")?.unwrap_or(true),
            rows: vec![],
            latest: "Loading local data…".into(),
            search: String::new(),
            continent: "All".into(),
            family: 0,
            selected: BTreeSet::new(),
            presets: store::get(&db, "presets")?.unwrap_or_default(),
            preset: String::new(),
            inventory: vec![],
            plan: None,
            ip: String::new(),
            config: store::get(&db, "config")?.unwrap_or_default(),
            tcp_confirmed: false,
            profiles: store::get(&db, "profiles")?.unwrap_or_else(dns::defaults),
            host: String::new(),
            show: reports.first().map_or(0, |x| x.0),
            reports,
            db,
            left: (0, 0),
            right: (0, 0),
            delete: None,
        };
        app.job("History", &["Cache", "History"], false, || {
            let c = store::open()?;
            pm::stage("Cache", "Reading saved endpoints");
            let rows = store::endpoints(&c)?;
            let latest = store::latest(&c)?;
            pm::stage("History", "Loading diagnostic history");
            Ok(Event::Loaded(store::history(&c)?, rows, latest))
        });
        Ok(app)
    }
    fn job(
        &mut self,
        name: &str,
        stages: &[&str],
        cancel: bool,
        task: impl FnOnce() -> Result<Event> + Send + 'static,
    ) {
        if self.pending.is_some() {
            self.status = "Wait for the running job to finish".into();
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.status = format!("{name} in progress");
        let op = Operation::new(self.log.clone(), name, stages, cancel);
        self.operation = Some(op.clone());
        std::thread::spawn(move || {
            let _ = tx.send(op.run(task));
        });
    }
    fn poll(&mut self, ctx: &egui::Context) -> Result<()> {
        if let Some(rx) = &self.pending {
            ctx.request_repaint_after(Duration::from_millis(150));
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(_) => Err(anyhow::anyhow!("Worker stopped unexpectedly")),
            };
            self.pending = None;
            self.operation = None;
            match result? {
                Event::Loaded(reports, rows, latest) => {
                    self.show = reports.first().map_or(0, |v| v.0);
                    self.reports = reports;
                    self.rows = rows;
                    self.latest = latest;
                    self.status = "Local data ready".into();
                }
                Event::Checked(id, report, latest, rows) => {
                    self.latest = latest;
                    self.rows = rows;
                    self.plan = None;
                    self.reports.insert(0, (id, report));
                    self.show = id;
                    if !(self.vpn && self.page == 0) {
                        self.page = 6;
                    }
                    self.status = format!("Relay report #{id} saved");
                }
                Event::Exported(path) => self.status = format!("Saved {path}"),
                Event::Stored(id, r) => {
                    for ip in r
                        .routes
                        .iter()
                        .flat_map(|v| &v.hops)
                        .flat_map(|h| h.addresses())
                    {
                        self.geo.enqueue(ip)
                    }
                    self.reports.insert(0, (id, r));
                    self.show = id;
                    self.status = format!("Saved test #{id}")
                }
                Event::Refresh(msg, rows) => {
                    self.latest = msg;
                    self.rows = rows;
                    self.status = "Steam configuration retrieved".into();
                    self.plan = None
                }
                Event::Inventory(v) => {
                    self.inventory = v;
                    self.inspected = true;
                    self.status = format!(
                        "Rules inspected {} · connectivity inconclusive",
                        crate::now()
                    )
                }
            }
        }
        Ok(())
    }
    fn refresh(&mut self) {
        self.job(
            "SDR discovery",
            &["Download", "Parse", "Database"],
            true,
            || {
                pm::stage("Download", "Downloading Steam SDR configuration");
                let raw = discovery::fetch()?;
                let mut c = store::open()?;
                pm::event(
                    "SUCCESS",
                    "Discovery",
                    "Steam response received",
                    "api.steampowered.com",
                    &format!("{} bytes", raw.len()),
                );
                let message = store::cache(&mut c, &raw)?;
                Ok(Event::Refresh(message, store::endpoints(&c)?))
            },
        )
    }

    fn report_options(&mut self, ui: &mut Ui) {
        let countries = self
            .rows
            .iter()
            .map(|r| crate::relay_summary::country(&r.country))
            .filter(|n| *n != "Unknown")
            .collect::<BTreeSet<_>>();
        let count = countries
            .iter()
            .filter(|n| !self.scope.excluded.contains(**n))
            .count();
        ui.horizontal_wrapped(|ui| {
            ui.label("Report");
            ui.selectable_value(&mut self.scope.all_listings, false, "One per country");
            ui.selectable_value(&mut self.scope.all_listings, true, "All listings");
            if !self.scope.all_listings {
                if countries.is_empty() {
                    ui.weak("All known countries after refresh");
                } else {
                    ui.menu_button(format!("Countries  {count}/{}", countries.len()), |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Select all").clicked() {
                                self.scope.excluded.clear();
                            }
                            if ui.button("Clear").clicked() {
                                self.scope.excluded =
                                    countries.iter().map(|n| n.to_string()).collect();
                            }
                        });
                        egui::ScrollArea::vertical()
                            .max_height(240.)
                            .show(ui, |ui| {
                                for name in countries {
                                    let mut included = !self.scope.excluded.contains(name);
                                    if ui.checkbox(&mut included, name).changed() {
                                        if included {
                                            self.scope.excluded.remove(name);
                                        } else {
                                            self.scope.excluded.insert(name.to_owned());
                                        }
                                    }
                                }
                            });
                    });
                }
            }
            if ui
                .button("Reset")
                .on_hover_text("Restore one listing per known country")
                .clicked()
            {
                self.scope = Default::default();
            }
        });
    }
    fn check_relays(&mut self) {
        let scope = self.scope.clone();
        if !scope.all_listings
            && !scope.excluded.is_empty()
            && self.rows.iter().all(|r| {
                let name = crate::relay_summary::country(&r.country);
                name == "Unknown" || scope.excluded.contains(name)
            })
        {
            self.status = "Choose a country or reset the report selection".into();
            return;
        }

        self.job(
            "Relay check",
            &["Download", "Parse", "Database", "History", "Save"],
            true,
            move || {
                pm::stage("Download", "Refreshing the Steam directory");
                let raw = discovery::fetch()?;
                let mut db = store::open()?;
                let latest = store::cache(&mut db, &raw)?;
                let rows = store::endpoints(&db)?;
                pm::stage("History", "Matching saved TCP and ICMP measurements");
                let report = crate::relay_summary::summarize(&rows, &store::history(&db)?, &scope);
                pm::stage("Save", "Saving relay statistics");
                let id = store::save(&db, &report)?;
                Ok(Event::Checked(id, report, latest, rows))
            },
        );
    }
    fn vpn_home(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(12.);
            ui.label(RichText::new("STEAM RELAY DIRECTORY").size(12.).strong());
            let stage = self.operation.as_ref().map(|op| op.stage_label());
            ui.heading(stage.as_deref().unwrap_or(if self.rows.is_empty() {
                "Ready for discovery"
            } else {
                "Ready to check"
            }));
            let scale = if ui.ctx().screen_rect().height() < 650. {
                1.
            } else {
                1.35
            };
            ui.add_space(10.);
            let active = self.pending.is_none();
            let response = ui.add_enabled(
                active,
                egui::Button::new("")
                    .min_size(egui::vec2(176., 176.) * scale)
                    .frame(false),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, active, "Check relays")
            });
            let c = response.rect.center();
            let color = ui.visuals().hyperlink_color;
            let painter = ui.painter();
            for radius in [76., 84.] {
                painter.circle_stroke(
                    c,
                    radius * scale,
                    egui::Stroke::new(if response.has_focus() { 3. } else { 1. }, color),
                );
            }
            painter.circle_filled(
                c,
                69. * scale,
                if active {
                    if response.hovered() {
                        Color32::from_rgb(77, 61, 195)
                    } else {
                        Color32::from_rgb(89, 70, 212)
                    }
                } else {
                    theme::BORDER
                },
            );
            for i in 0..4 {
                let base = c + egui::vec2(-18. + 12. * i as f32, -5.) * scale;
                painter.line_segment(
                    [base, base - egui::vec2(0., 8. + 7. * i as f32) * scale],
                    egui::Stroke::new(6., Color32::WHITE),
                );
            }
            painter.text(
                c + egui::vec2(0., 21.) * scale,
                egui::Align2::CENTER_CENTER,
                if active { "Check relays" } else { "Working..." },
                egui::FontId::proportional(16. * scale),
                Color32::WHITE,
            );
            if response.clicked() {
                self.check_relays();
            }
            ui.label("Refresh Steam locations and summarize saved tests.");
            ui.weak("Uses local results. No new TCP or route probes.");
            ui.add_space(12.);
        });
        if let Some((id, r)) = self.reports.iter().find(|(_, r)| !r.relays.is_empty()) {
            theme::section(ui, "Latest relay check");
            ui.label(&r.time);
            for note in r.notes.iter().take(2) {
                ui.label(note);
            }
            if ui.link("Open report").clicked() {
                self.show = *id;
                self.page = 6;
            }
        }
        theme::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.columns(2, |cols| {
                cols[0].heading(format!("{} relay listings", self.rows.len()));
                if cols[0].link("Choose a server").clicked() {
                    self.page = 1;
                }
                cols[1].heading(format!("{} saved reports", self.reports.len()));
                if cols[1].link("View test history").clicked() {
                    self.page = 6;
                }
            });
            ui.separator();
            ui.weak(&self.latest);
        });
        ui.horizontal_wrapped(|ui| {
            for page in [2, 3, 4] {
                if ui.button(PAGES[page]).clicked() {
                    self.page = page;
                }
            }
        });
    }
    fn dashboard(&mut self, ui: &mut Ui) {
        ui.add_enabled_ui(self.pending.is_none(), |ui| self.report_options(ui));
        if self.vpn {
            return self.vpn_home(ui);
        }

        let countries = self
            .rows
            .iter()
            .map(|r| &r.country)
            .filter(|s| s.as_str() != "Unknown")
            .collect::<BTreeSet<_>>();
        let pops = self.rows.iter().map(|r| &r.code).collect::<BTreeSet<_>>();

        let metrics = [
            ("Endpoints", self.rows.len()),
            ("Relay regions", pops.len()),
            ("Countries", countries.len()),
            ("Saved tests", self.reports.len()),
        ];
        let mut distribution = BTreeMap::new();
        for r in &self.rows {
            *distribution.entry(r.continent.clone()).or_insert(0usize) += 1;
        }
        let mut distribution: Vec<_> = distribution.into_iter().collect();
        distribution.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        theme::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.heading("Steam relay network");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            self.pending.is_none(),
                            egui::Button::new(
                                RichText::new("Refresh relays").color(Color32::WHITE),
                            )
                            .fill(theme::PRIMARY),
                        )
                        .clicked()
                    {
                        self.refresh();
                    }
                });
            });
            ui.weak(&self.latest);
            ui.add_space(6.);
            ui.columns(4, |cols| {
                for (col, (label, value)) in cols.iter_mut().zip(metrics) {
                    col.label(
                        RichText::new(value.to_string())
                            .monospace()
                            .size(27.)
                            .strong(),
                    );
                    col.label(label);
                }
            });
            ui.add_space(6.);
            ui.separator();
            if distribution.is_empty() {
                ui.label(
                    "Refresh relays to load Steam locations, then choose an endpoint to trace.",
                );
            } else {
                ui.strong("Endpoints by continent");
                for (name, total) in distribution {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(egui::vec2(146., 22.), |ui| {
                            if ui
                                .link(&name)
                                .on_hover_text("Browse these endpoints")
                                .clicked()
                            {
                                self.continent = name;
                                self.search.clear();
                                self.family = 0;
                                self.page = 1;
                            }
                        });
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2((ui.available_width() - 68.).max(40.), 8.),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            rect,
                            4,
                            ui.visuals().widgets.inactive.weak_bg_fill,
                        );
                        let mut bar = rect;
                        bar.set_width(
                            (rect.width() * total as f32 / self.rows.len() as f32).max(2.),
                        );
                        ui.painter()
                            .rect_filled(bar, 4, ui.visuals().hyperlink_color);
                        ui.monospace(total.to_string());
                    });
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (page, label) in [
                (1, "Browse endpoints"),
                (2, "Trace a route"),
                (3, "Benchmark DNS"),
            ] {
                if ui.button(label).clicked() {
                    self.page = page;
                }
            }
        });
        theme::section(ui, "Latest measurements");
        let status = self.reports.iter().flat_map(|x| &x.1.routes).next().map_or(
            "No route observations".into(),
            |r| {
                format!(
                    "Last network probe · {} · {}",
                    r.time,
                    if r.hops.iter().any(|h| h.reached()) {
                        "destination replied"
                    } else {
                        "destination unconfirmed"
                    }
                )
            },
        );
        ui.label(status);
        dashboard_components::context(
            ui,
            &self.reports,
            self.inspected
                .then(|| self.inventory.iter().filter(|v| v.1 == "Enabled").count()),
        );
        ui.add_space(16.);
        ui.horizontal_wrapped(|ui| {
            ui.heading("Recent tests");
            if !self.reports.is_empty() && ui.link("View all tests").clicked() {
                self.page = 6;
            }
        });
        theme::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if self.reports.is_empty() {
                ui.label("Run a route test or DNS benchmark to see results here.");
            }
            for (id, r) in self.reports.iter().take(5) {
                if ui
                    .link(format!("#{id}   {}   {}", r.time, r.title))
                    .clicked()
                {
                    self.show = *id;
                    self.page = 6
                }
            }
        });
        if let Some(route) = self.reports.iter().flat_map(|v| &v.1.routes).next() {
            ui.separator();
            route_analyzer_ui::draw(ui, route, &self.geo)
        }
    }
    fn explorer(&mut self, ui: &mut Ui) {
        ui.weak(&self.latest);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(self.pending.is_none(), egui::Button::new("Refresh"))
                .clicked()
            {
                self.refresh()
            }
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Find IP, region or country   Ctrl+F")
                    .desired_width(245.),
            );
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::F)) {
                search.request_focus();
            }
            egui::ComboBox::from_id_salt("continent")
                .selected_text(&self.continent)
                .show_ui(ui, |ui| {
                    for item in std::iter::once("All").chain(
                        self.rows
                            .iter()
                            .map(|r| r.continent.as_str())
                            .collect::<BTreeSet<_>>(),
                    ) {
                        ui.selectable_value(&mut self.continent, item.to_owned(), item);
                    }
                });
            for (i, label) in ["Both", "IPv4", "IPv6"].iter().enumerate() {
                ui.selectable_value(&mut self.family, i, *label);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.hyperlink_to("Steam SDR source", discovery::SOURCE);
            ui.weak(
                "Locate sends the public IP to your GeoIP provider. Locations are approximate.",
            );
        });
        let term = self.search.trim().to_lowercase();
        let visible: Vec<_> = self
            .rows
            .iter()
            .filter(|r| {
                (self.continent == "All" || self.continent == r.continent)
                    && (self.family == 0 || (self.family == 1) == r.ip.is_ipv4())
                    && format!("{} {}", r.label(), r.country)
                        .to_lowercase()
                        .contains(&term)
            })
            .collect();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} shown · {} selected",
                visible.len(),
                self.selected.len()
            ));
            if ui.button("Select visible").clicked() {
                self.selected.extend(visible.iter().map(|r| r.key()))
            }
            if ui.button("Clear").clicked() {
                self.selected.clear()
            }
            if ui.button("Manage selection").clicked() {
                self.page = 5
            }
        });
        if visible.is_empty() {
            if self.rows.is_empty() {
                ui.label("Refresh relays to load the Steam directory.");
            } else if ui.button("No matches - Reset filters").clicked() {
                self.search.clear();
                self.family = 0;
                self.continent = "All".into();
            }
        }
        for r in visible {
            ui.separator();
            ui.push_id(r.key(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    let mut checked = self.selected.contains(&r.key());
                    if ui.checkbox(&mut checked, "").changed() {
                        if checked {
                            self.selected.insert(r.key());
                        } else {
                            self.selected.remove(&r.key());
                        }
                    }
                    ui.monospace(r.ip.to_string());
                    if crate::ip_classifier::classify(r.ip).eligible()
                        && self.geo.provider != Provider::Off
                    {
                        if ui.small_button("Locate").clicked() {
                            self.geo.enqueue(r.ip);
                        }
                        if let Some(Ok(m)) = self.geo.results.get(&r.ip) {
                            ui.label(format!("~ {} {} {}", m.country, m.region, m.network.asn));
                        } else if self.geo.results.contains_key(&r.ip) {
                            ui.weak(self.geo.status(r.ip));
                        }
                    }
                    if ui.button("Trace").clicked() {
                        self.ip = r.ip.to_string();
                        if let Some([low, _]) = r.ports {
                            self.config.port = low;
                        }
                        self.config.mode = Mode::Trace;
                        self.tcp_confirmed = false;
                        self.page = 2;
                    }
                    if ui
                        .small_button(&r.code)
                        .on_hover_text("Select entire region")
                        .clicked()
                    {
                        self.selected.extend(
                            self.rows
                                .iter()
                                .filter(|v| v.code == r.code)
                                .map(|v| v.key()),
                        )
                    }
                    if r.country != "Unknown"
                        && ui
                            .small_button(&r.country)
                            .on_hover_text("Select entire country")
                            .clicked()
                    {
                        self.selected.extend(
                            self.rows
                                .iter()
                                .filter(|v| v.country == r.country)
                                .map(|v| v.key()),
                        )
                    }
                    ui.label(&r.description);
                    ui.weak(
                        r.ports
                            .map_or("Unknown ports".into(), |[a, b]| format!("Ports {a}-{b}")),
                    );
                });
            });
        }
    }
    fn analyzer(&mut self, ui: &mut Ui) -> Result<()> {
        theme::section(ui, "Probe target");
        ui.horizontal_wrapped(|ui| {
            ui.label("Destination IP");
            if ui
                .add(egui::TextEdit::singleline(&mut self.ip).hint_text("IPv4 or IPv6 address"))
                .changed()
            {
                self.tcp_confirmed = false
            }
            if ui.link("Choose relay").clicked() {
                self.page = 1
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (Mode::Trace, "ICMP trace"),
                (Mode::Echo, "ICMP echo"),
                (Mode::Udp, "UDP hop limits"),
                (Mode::Tcp, "TCP connect"),
            ] {
                ui.selectable_value(&mut self.config.mode, mode, label);
            }
        });
        theme::section(ui, "Probe options");
        controls(ui, &mut self.config);
        if matches!(self.config.mode, Mode::Tcp | Mode::Udp) {
            ui.horizontal(|ui| {
                ui.label("Service port");
                if ui
                    .add(egui::DragValue::new(&mut self.config.port).range(1..=65535))
                    .changed()
                {
                    self.tcp_confirmed = false
                }
            });
            if self.config.mode == Mode::Tcp {
                ui.checkbox(
                    &mut self.tcp_confirmed,
                    "I verified this destination provides a TCP service on this port",
                );
            } else {
                ui.label("UDP requires a discovered relay port. A silent socket cannot identify intermediate routers. A UDP probe is not a game handshake.");
            }
        }
        ui.weak("A direct IP bypasses DNS. Probe times do not measure CS2 gameplay.");
        if ui
            .add_enabled(self.pending.is_none(), theme::primary("Run diagnostic"))
            .on_disabled_hover_text("Wait for the current task to finish")
            .clicked()
        {
            let ip: IpAddr = self
                .ip
                .trim()
                .parse()
                .context("Enter a valid IPv4 or IPv6 address")?;
            let c = self.config.clone();
            ensure!(
                c.mode != Mode::Tcp || self.tcp_confirmed,
                "Confirm a known TCP service first"
            );
            ensure!(
                c.mode != Mode::Udp
                    || self
                        .rows
                        .iter()
                        .any(|r| r.ip == ip
                            && r.ports.is_some_and(|[a, b]| (a..=b).contains(&c.port))),
                "Select a port within this relay's SDR interval"
            );
            self.job("Route Analyzer", &["Route", "Save"], true, move || {
                let mut r = Report {
                    time: crate::now(),
                    title: format!("{:?} · {ip}", c.mode),
                    ..Default::default()
                };
                r.routes.push(route::run(ip, c)?);
                persist(r)
            });
        }
        self.current(ui)
    }
    fn lab(&mut self, ui: &mut Ui) -> Result<()> {
        theme::section(ui, "DNS benchmark");
        ui.weak("Compare hostname lookups. The system resolver uses the OS cache and reports no TTL. Steam relay IPs bypass DNS.");
        ui.horizontal(|ui| {
            ui.label("Hostname");
            ui.add(egui::TextEdit::singleline(&mut self.host).hint_text("example.com"));
        });
        theme::section(ui, "Resolver profiles");
        let mut remove = self.remove_profile;
        for (i, p) in self.profiles.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.enabled, "");
                    if p.protocol == Transport::System {
                        ui.label(&p.name);
                        return;
                    }
                    ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(95.));
                    ui.add(
                        egui::TextEdit::singleline(&mut p.ip)
                            .desired_width(150.)
                            .hint_text("Resolver IP"),
                    );
                    egui::ComboBox::from_id_salt("protocol")
                        .selected_text(format!("{:?}", p.protocol))
                        .show_ui(ui, |ui| {
                            for t in [
                                Transport::Udp,
                                Transport::Tcp,
                                Transport::Https,
                                Transport::Tls,
                            ] {
                                ui.selectable_value(&mut p.protocol, t, format!("{t:?}"));
                            }
                        });
                    if matches!(p.protocol, Transport::Https | Transport::Tls) {
                        ui.add(
                            egui::TextEdit::singleline(&mut p.host)
                                .hint_text("TLS hostname")
                                .desired_width(150.),
                        );
                    }
                    if ui.small_button("Remove").clicked() {
                        remove = Some(i)
                    }
                });
            });
        }
        if let Some(i) = remove {
            if ui
                .button(format!("Confirm removal of {}", self.profiles[i].name))
                .clicked()
            {
                self.profiles.remove(i);
                remove = None;
            }
            if ui.small_button("Cancel removal").clicked() {
                remove = None
            }
        }
        self.remove_profile = remove;
        if ui.button("+ Resolver").clicked() {
            self.profiles.push(Profile {
                name: format!("Custom {}", self.profiles.len()),
                ip: String::new(),
                host: String::new(),
                protocol: Transport::Udp,
                enabled: true,
            })
        }
        if ui.button("Save profiles").clicked() {
            store::set(&self.db, "profiles", &self.profiles)?;
            self.status = "Profiles saved".into()
        }
        controls(ui, &mut self.config);
        ui.weak("Optional traces send ICMP to each distinct address only when answers vary. Maximum 8 targets. Use only hostnames you intend to probe.");
        let run = ui
            .add_enabled(self.pending.is_none(), theme::primary("Benchmark DNS"))
            .on_disabled_hover_text("Wait for the current task to finish")
            .clicked();
        let trace = ui
            .button("Benchmark and trace differing addresses")
            .clicked();
        if run || trace {
            let host = self.host.trim().to_owned();
            let profiles = self.profiles.clone();
            let mut c = self.config.clone();
            c.mode = Mode::Trace;
            let mut names = BTreeSet::new();
            for p in profiles.iter().filter(|p| p.enabled) {
                ensure!(
                    !p.name.is_empty() && names.insert(&p.name),
                    "Use unique profile names"
                )
            }
            self.job(
                "DNS Lab",
                if trace {
                    &["DNS", "Compare", "Route", "Save"]
                } else {
                    &["DNS", "Compare", "Save"]
                },
                true,
                move || {
                    let mut r = Report {
                        time: crate::now(),
                        title: format!("DNS · {host}"),
                        ..Default::default()
                    };
                    r.dns = dns::bench(&host, &profiles, c.count, c.timeout)?;
                    pm::checkpoint()?;
                    pm::stage("Compare", "Comparing address sets by round");
                    let (message, ips, varies) = dns::comparison(&r.dns);
                    pm::event("INFO", "DNS", &message, &host, "");
                    if trace && varies {
                        if ips.len() > 8 {
                            r.notes.push("Over 8 addresses. Trace individually.".into())
                        } else {
                            for ip in ips {
                                match route::run(ip, c.clone()) {
                                    Ok(v) => r.routes.push(v),
                                    Err(e) => r.notes.push(e.to_string()),
                                }
                            }
                        }
                    } else if trace {
                        r.notes
                            .push("No confirmed address difference to trace.".into())
                    }
                    persist(r)
                },
            );
        }
        self.current(ui)
    }
    fn current(&mut self, ui: &mut Ui) -> Result<()> {
        let mut export_job = None;
        if let Some((id, r)) = self.reports.iter().find(|v| v.0 == self.show) {
            ui.separator();
            ui.heading(format!("#{id}   {}", r.title));
            ui.weak(&r.time);
            ui.horizontal_wrapped(|ui| {
                for kind in ["csv", "json", "md", "html"] {
                    if ui.small_button(format!("Export {kind}")).clicked() {
                        export_job = Some((*id, kind))
                    }
                }
            });
            if !r.relays.is_empty() {
                ui.label("Saved results by IP. Ratios show successful runs / total runs.");
                egui::ScrollArea::vertical()
                    .id_salt(("relay-history", id))
                    .max_height(280.)
                    .show(ui, |ui| {
                        egui::Grid::new(("relay-table", id))
                            .striped(true)
                            .show(ui, |ui| {
                                for title in [
                                    "Country",
                                    "Region",
                                    "IP",
                                    "TCP",
                                    "Mean TCP",
                                    "ICMP trace",
                                    "Last hops",
                                ] {
                                    ui.strong(title);
                                }
                                ui.end_row();
                                for entry in &r.relays {
                                    let m = &entry.saved;
                                    let ratio = |n: usize, total: usize| {
                                        if total == 0 {
                                            "Untested".to_string()
                                        } else {
                                            format!("{n}/{total}")
                                        }
                                    };
                                    ui.label(crate::relay_summary::country(
                                        &entry.endpoint.country,
                                    ));
                                    ui.label(&entry.endpoint.code)
                                        .on_hover_text(&entry.endpoint.description);
                                    ui.monospace(entry.endpoint.ip.to_string());
                                    ui.label(ratio(m.tcp_connected, m.tcp_runs));
                                    ui.label(
                                        m.tcp_mean_ms.map_or("-".into(), |v| format!("{v:.1} ms")),
                                    );
                                    ui.label(ratio(m.reached, m.traces));
                                    ui.label(
                                        m.last_trace_hops.map_or("-".into(), |v| v.to_string()),
                                    )
                                    .on_hover_text(
                                        m.last_trace_time.as_deref().unwrap_or("No saved trace"),
                                    );
                                    ui.end_row();
                                }
                            });
                    });
            }
            for n in &r.notes {
                ui.label(n);
            }
            if !r.dns.is_empty() {
                ui.label(dns::comparison(&r.dns).0);
                for line in dns::provider_stats(&r.dns) {
                    ui.monospace(line);
                }
                for d in &r.dns {
                    ui.monospace(format!(
                        "{} · {:?} · {} · round {} · {:.1} ms · {}",
                        d.profile.name,
                        d.profile.protocol,
                        d.kind,
                        d.round,
                        d.elapsed,
                        d.error.clone().unwrap_or_else(|| d
                            .answers
                            .iter()
                            .map(|(ip, ttl)| format!(
                                "{ip} TTL {}",
                                ttl.map_or("n/a".into(), |x| x.to_string())
                            ))
                            .collect::<Vec<_>>()
                            .join(", "))
                    ));
                }
            }
            for (i, v) in r.routes.iter().enumerate() {
                ui.push_id(i, |ui| route_analyzer_ui::draw(ui, v, &self.geo));
            }
        }
        if let Some((id, kind)) = export_job {
            self.job("Report export", &["Load", "Write"], false, move || {
                pm::stage("Load", "Reading report");
                let raw: String =
                    store::open()?
                        .query_row("SELECT body FROM history WHERE id=?", [id], |r| r.get(0))?;
                pm::stage("Write", &format!("Writing {kind}"));
                Ok(Event::Exported(
                    export::write(&serde_json::from_str(&raw)?, kind)?
                        .display()
                        .to_string(),
                ))
            });
        }
        Ok(())
    }
    fn history(&mut self, ui: &mut Ui) -> Result<()> {
        if self.reports.is_empty() {
            ui.label("Your first completed test will appear here.");
            ui.horizontal_wrapped(|ui| {
                if ui.add(theme::primary("Trace a route")).clicked() {
                    self.page = 2;
                }
                if ui.button("Benchmark DNS").clicked() {
                    self.page = 3;
                }
            });
        }
        for (id, r) in &self.reports {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        *id == self.show,
                        format!("#{id}   {}   {}", r.time, r.title),
                    )
                    .clicked()
                {
                    self.show = *id;
                    for ip in r
                        .routes
                        .iter()
                        .flat_map(|v| &v.hops)
                        .flat_map(|h| h.addresses())
                    {
                        self.geo.enqueue(ip)
                    }
                }
                if ui.small_button("Delete").clicked() {
                    self.delete = Some(*id)
                }
            });
        }
        if let Some(id) = self.delete {
            if ui.button(format!("Confirm deletion of #{id}")).clicked() {
                self.db.execute("DELETE FROM history WHERE id=?", [id])?;
                self.reports.retain(|v| v.0 != id);
                self.status = format!("Deleted report #{id}");
                self.log.emit("ui", "INFO", "History", &self.status, "", "");
                self.delete = None;
            }
            if ui.button("Cancel").clicked() {
                self.delete = None
            }
        }
        self.current(ui)
    }
    fn comparisons(&mut self, ui: &mut Ui) {
        ui.label("Choose two saved measurements. Differences describe observations only.");
        if self
            .reports
            .iter()
            .map(|(_, r)| r.routes.len())
            .sum::<usize>()
            < 2
        {
            ui.label("Run two route measurements to compare their observed hops.");
            if ui.add(theme::primary("Open Route Analyzer")).clicked() {
                self.page = 2;
            }
        } else {
            ui.label("Choose a baseline (A) and a second measurement (B) to compare hops.");
        }
        let mut a = None;
        let mut b = None;
        for (id, r) in &self.reports {
            for (i, v) in r.routes.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.left, (*id, i), "A");
                    ui.selectable_value(&mut self.right, (*id, i), "B");
                    ui.label(format!(
                        "#{id} · {} · {} · {:?}",
                        v.time, v.ip, v.config.mode
                    ));
                });
                if self.left == (*id, i) {
                    a = Some(v)
                }
                if self.right == (*id, i) {
                    b = Some(v)
                }
            }
        }
        if let (Some(a), Some(b)) = (a, b) {
            ui.separator();
            ui.label(a.summary());
            ui.label(b.summary());
            for line in compare::routes(a, b) {
                ui.monospace(line);
            }
        }
    }
    fn picker(&mut self, ui: &mut Ui) -> Result<()> {
        ui.label(
            "Selection profiles store exact endpoints. Loading a profile never changes policy.",
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Select regions and countries").clicked() {
                self.page = 1
            }
            if ui.text_edit_singleline(&mut self.preset).changed() {
                self.overwrite = false;
            }
        });
        if ui
            .button(if self.overwrite {
                "Confirm preset replacement"
            } else {
                "Save selection"
            })
            .clicked()
        {
            if self.presets.contains_key(&self.preset) && !self.overwrite {
                self.overwrite = true;
            } else {
                self.overwrite = false;
                ensure!(!self.preset.trim().is_empty(), "Name the profile first");
                self.presets
                    .insert(self.preset.clone(), self.selected.clone());
                store::set(&self.db, "presets", &self.presets)?;
                self.status = "Selection saved".into();
            }
        }
        let mut forget = self.confirm_preset.clone();
        for (name, keys) in &self.presets {
            ui.horizontal(|ui| {
                if ui.button(format!("Load {name}")).clicked() {
                    self.selected = keys.clone();
                    self.preset = name.clone();
                    self.overwrite = false;
                }
                if ui.small_button("Delete preset").clicked() {
                    forget = Some(name.clone())
                }
            });
        }
        if let Some(name) = forget {
            if ui.button(format!("Confirm deleting {name}")).clicked() {
                self.presets.remove(&name);
                self.confirm_preset = None;
                store::set(&self.db, "presets", &self.presets)?;
                self.status = "Preset deleted".into();
            } else {
                self.confirm_preset = Some(name);
            }
            if ui.button("Keep preset").clicked() {
                self.confirm_preset = None;
            }
        }
        ui.separator();
        ui.heading("Windows Firewall");
        ui.label("Rules apply to outbound UDP for all programs. Inspection reads the local inventory against Windows. Refresh after elevation. Reachability remains inconclusive.");
        if ui
            .add_enabled(
                self.pending.is_none(),
                theme::primary("Inspect Windows rules"),
            )
            .on_disabled_hover_text("Wait for the current task to finish")
            .clicked()
        {
            self.job("Firewall", &["Inspect"], true, || {
                pm::stage("Inspect", "Reading Windows Firewall inventory");
                Ok(Event::Inventory(firewall::inspect(&store::open()?)?))
            })
        }
        let chosen: Vec<_> = self
            .rows
            .iter()
            .filter(|r| self.selected.contains(&r.key()))
            .collect();
        ui.label(format!(
            "{} current · {} stale selections · {} inventoried rules",
            chosen.len(),
            self.selected.len() - chosen.len(),
            self.inventory.len()
        ));
        if ui.button("Preview block selection").clicked() {
            ensure!(
                chosen.len() == self.selected.len(),
                "Remove stale selections before blocking"
            );
            let known = firewall::inventory(&self.db)?;
            let rules = chosen
                .into_iter()
                .filter(|e| !known.iter().any(|k| k.endpoint.key() == e.key()))
                .cloned()
                .map(Rule::new)
                .collect();
            self.plan = Some(Plan {
                action: Action::Block,
                rules,
            });
        }
        if ui.button("Preview unblock selection").clicked() {
            self.plan = Some(Plan {
                action: Action::Remove,
                rules: firewall::inventory(&self.db)?
                    .into_iter()
                    .filter(|k| self.selected.contains(&k.endpoint.key()))
                    .collect(),
            });
        }
        if ui
            .button("Emergency restore · preview removal of all owned rules")
            .clicked()
        {
            self.plan = Some(Plan {
                action: Action::Remove,
                rules: firewall::inventory(&self.db)?,
            })
        }
        if let Some(p) = self.plan.clone() {
            ui.group(|ui| {
                ui.monospace(p.preview());
            });
            if ui.button("Confirm and request elevation").clicked() {
                ensure!(
                    self.pending.is_none(),
                    "Wait for the running operation to finish"
                );
                let plan = p.clone();
                self.inspected = false;
                self.job(
                    "Firewall",
                    &["Confirm", "Apply", "Verify"],
                    false,
                    move || {
                        pm::stage("Confirm", "Waiting for UAC and user confirmation");
                        let c = store::open()?;
                        firewall::request(&c, &plan)?;
                        pm::stage("Verify", "Re-reading Windows Firewall inventory");
                        Ok(Event::Inventory(firewall::inspect(&c)?))
                    },
                );
                self.plan = None
            }
            if ui.button("Cancel preview").clicked() {
                self.plan = None
            }
        }
        for (r, s) in &self.inventory {
            ui.push_id(&r.id, |ui| {
                ui.label(format!("{} · {s} · {}", r.endpoint.label(), r.id));
                if !self.rows.iter().any(|v| v.key() == r.endpoint.key()) {
                    ui.colored_label(theme::status_color(ui, "WARNING"), "Stale endpoint");
                }
                ui.horizontal(|ui| {
                    for action in [Action::Enable, Action::Disable, Action::Remove] {
                        if ui.small_button(format!("Preview {action:?}")).clicked() {
                            self.plan = Some(Plan {
                                action,
                                rules: vec![r.clone()],
                            })
                        }
                    }
                });
            });
        }
        let mut stmt = self
            .db
            .prepare("SELECT stamp,event FROM audit ORDER BY id DESC LIMIT 50")?;
        let log = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        ui.collapsing("Recent audit log", |ui| {
            for (t, e) in log {
                ui.monospace(format!("{t}  {e}"));
            }
        });
        Ok(())
    }
    fn page(&mut self, ui: &mut Ui) -> Result<()> {
        if self.page == 0 {
            self.dashboard(ui);
            return Ok(());
        }
        theme::surface(ui)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                self.workspace(ui)
            })
            .inner
    }
    fn workspace(&mut self, ui: &mut Ui) -> Result<()> {
        match self.page {
            1 => self.explorer(ui),
            2 => self.analyzer(ui)?,
            3 => self.lab(ui)?,
            4 => self.comparisons(ui),
            5 => self.picker(ui)?,
            6 => self.history(ui)?,
            8 => {
                if let Some((rows, json)) = self.viewer.draw(ui, &self.log) {
                    self.job("Activity export", &["Write"], false, move || {
                        pm::stage("Write", "Exporting visible activity");
                        let ext = if json { "json" } else { "txt" };
                        let path = crate::folder()?
                            .join(format!("activity-{}.{ext}", uuid::Uuid::new_v4()));
                        std::fs::write(&path, crate::activity_logger::render(&rows, json)?)?;
                        Ok(Event::Exported(path.display().to_string()))
                    });
                }
            }
            _ => {
                theme::section(ui, "Layout");
                if ui
                    .checkbox(&mut self.vpn, "VPN-style dashboard and compact menu")
                    .changed()
                {
                    store::set(&self.db, "vpn-layout", &self.vpn)?;
                }
                ui.weak("Layout only. Your network connection stays unchanged.");
                theme::section(ui, "Network metadata");
                ui.label("Automatic enrichment sends public responder IPs to the selected provider. FlagCDN receives only the ISO code in the request path. Locations are approximate.");
                let mut provider = self.geo.provider;
                ui.horizontal_wrapped(|ui| {
                    for p in [Provider::Off, Provider::IpWho, Provider::IpApi] {
                        ui.selectable_value(&mut provider, p, p.label());
                    }
                });
                if provider != self.geo.provider {
                    store::set(&self.db, "geo-provider", &provider)?;
                    self.geo.reset(provider);
                    self.status = "GeoIP preference saved".into();
                }
                ui.separator();
                theme::section(ui, "Activity retention");
                ui.horizontal(|ui| {
                    ui.label("Saved activity events");
                    ui.add(egui::DragValue::new(&mut self.retention).range(100..=10000));
                });
                if ui.button("Change retention").clicked() {
                    self.confirm_retention = true
                }
                if self.confirm_retention && ui.button("Cancel retention change").clicked() {
                    self.confirm_retention = false;
                }
                if self.confirm_retention && ui.button("Confirm and prune older activity").clicked()
                {
                    self.confirm_retention = false;
                    store::set(&self.db, "activity-limit", &self.retention)?;
                    self.log.retention(self.retention);
                    self.status = "Activity retention saved".into()
                }
                ui.weak("Debug messages remain in memory. The firewall audit is separate.");
                ui.separator();
                theme::section(ui, "Appearance and diagnostics");
                if ui.checkbox(&mut self.dark, "Dark theme").changed() {
                    store::set(&self.db, "dark", &self.dark)?
                }
                controls(ui, &mut self.config);
                if ui.button("Save probe defaults").clicked() {
                    store::set(&self.db, "config", &self.config)?;
                    self.status = "Probe defaults saved".into()
                }
                ui.label(format!(
                    "Local database and exports · {}",
                    crate::folder()?.display()
                ));
                ui.label("Times shown in UTC. History contains network identifiers. Review before sharing.");
                ui.separator();
                theme::section(ui, "About CS2 Network Intelligence");
                ui.label(concat!(
                    "Version ",
                    env!("CARGO_PKG_VERSION"),
                    "  /  MIT License"
                ));
                ui.collapsing("Project license", |ui| {
                    ui.label(include_str!("../LICENSE"));
                });
                ui.collapsing("Third-party notices", |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("notices")
                        .max_height(280.)
                        .show(ui, |ui| {
                            for section in
                                include_str!("../THIRD-PARTY-NOTICES.txt").split("\n\n==== ")
                            {
                                ui.label(section);
                            }
                        });
                });
            }
        }
        Ok(())
    }
}
fn persist(r: Report) -> Result<Event> {
    pm::commit()?;
    pm::stage("Save", "Saving measurements");
    Ok(Event::Stored(store::save(&store::open()?, &r)?, r))
}
fn controls(ui: &mut Ui, c: &mut Config) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Repeats");
        ui.add(egui::DragValue::new(&mut c.count).range(1..=10));
        ui.label("Timeout ms");
        ui.add(egui::DragValue::new(&mut c.timeout).range(100..=5000));
        ui.label("Hop limit");
        ui.add(egui::DragValue::new(&mut c.hops).range(1..=64));
        ui.checkbox(&mut c.reverse, "Reverse DNS");
    });
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        theme::apply(ctx, self.dark);
        if let Err(e) = self.poll(ctx) {
            self.status = format!("Operation stopped · {e:#}");
        }
        if let Some(op) = &self.operation {
            for ip in op.addresses() {
                self.geo.enqueue(ip)
            }
        }
        self.geo.poll(ctx);

        if let Err(e) = self.draw_window(ctx) {
            self.status = format!("{e:#}");
        }
    }
}
impl App {
    fn draw_window(&mut self, ctx: &egui::Context) -> Result<()> {
        let compact = ctx.screen_rect().width() < 990.;
        for (page, key) in [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
            egui::Key::Num8,
            egui::Key::Num9,
        ]
        .into_iter()
        .enumerate()
        {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::ALT, key)) {
                self.page = page;
            }
        }
        if self.vpn {
            ctx.style_mut(|style| {
                let v = &mut style.visuals;
                v.hyperlink_color = if self.dark {
                    Color32::from_rgb(183, 173, 255)
                } else {
                    Color32::from_rgb(79, 57, 185)
                };
                v.panel_fill = if self.dark {
                    Color32::from_rgb(32, 32, 55)
                } else {
                    Color32::WHITE
                };
                v.window_fill = if self.dark {
                    Color32::from_rgb(17, 17, 34)
                } else {
                    Color32::from_rgb(242, 240, 255)
                };
                v.selection.bg_fill = if self.dark {
                    Color32::from_rgb(78, 60, 172)
                } else {
                    Color32::from_rgb(225, 219, 255)
                };
                for w in [
                    &mut v.widgets.inactive,
                    &mut v.widgets.hovered,
                    &mut v.widgets.active,
                ] {
                    w.corner_radius = 16.into();
                }
            });
        } else {
            egui::SidePanel::left("primary-navigation")
                .resizable(false)
                .exact_width(if compact { 68. } else { 212. })
                .frame(
                    egui::Frame::new()
                        .fill(ctx.style().visuals.panel_fill)
                        .inner_margin(12),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) =
                            ui.allocate_exact_size(egui::vec2(40., 40.), egui::Sense::hover());
                        ui.painter().rect_filled(r, 9, theme::PRIMARY);
                        for (i, h) in [8., 15., 23.].iter().enumerate() {
                            let pos = r.left_bottom() + egui::vec2(12. + 8. * i as f32, -9.);
                            ui.painter().line_segment(
                                [pos, pos - egui::vec2(0., *h)],
                                egui::Stroke::new(4., Color32::WHITE),
                            );
                        }
                        if !compact {
                            ui.vertical(|ui| {
                                ui.strong("CS2 Network");
                                ui.small("INTELLIGENCE");
                            });
                        }
                    });
                    ui.add_space(8.);
                    ui.spacing_mut().item_spacing.y = 4.;
                    egui::ScrollArea::vertical()
                        .id_salt("navigation")
                        .show(ui, |ui| {
                            for (index, label) in PAGES.iter().enumerate() {
                                if let Some(title) = match index {
                                    0 => Some("NETWORK"),
                                    2 => Some("DIAGNOSTICS"),
                                    5 => Some("WORKSPACE"),
                                    _ => None,
                                } {
                                    ui.add_space(8.);
                                    if compact {
                                        ui.separator();
                                    } else {
                                        ui.label(
                                            RichText::new(title)
                                                .size(11.)
                                                .color(theme::status_color(ui, "DEBUG")),
                                        );
                                    }
                                }
                                if theme::navigation(ui, index, label, self.page == index, compact)
                                {
                                    self.page = index;
                                }
                            }
                        });
                });
        }
        let old_layout = self.vpn;
        egui::TopBottomPanel::top("workspace-header")
            .exact_height(58.)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(14.);
                    if self.vpn{
                        egui::ComboBox::from_id_salt("pages").width(176.).selected_text(PAGES[self.page]).show_ui(ui,|ui|{
                            for (i,label) in PAGES.iter().enumerate(){ui.selectable_value(&mut self.page,i,*label);}
                        });
                    }else{ui.heading(PAGES[self.page]);}
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(14.);
                        if ui.button(if self.vpn{"Classic layout"}else{"VPN layout"}).on_hover_text("Switch dashboard and navigation style").clicked(){self.vpn=!self.vpn;}
                        if !(self.vpn && self.page==0) && ui.add_enabled(self.pending.is_none(),theme::primary("Check relays")).on_hover_text("Refresh Steam's directory and summarize saved measurements. No live probes.").clicked(){self.check_relays();}
                        if self.pending.is_some() || self.geo.active.is_some(){ui.spinner();}
                        if ctx.screen_rect().width()>=1150.{ui.label(format!("GeoIP / {}",self.geo.provider.label()));}
                    });
                });
            });
        if old_layout != self.vpn {
            store::set(&self.db, "vpn-layout", &self.vpn)?;
        }
        egui::TopBottomPanel::bottom("operation-status")
            .max_height(ctx.screen_rect().height() * 0.39)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("active-ops")
                    .max_height(ctx.screen_rect().height() * 0.36)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .small_button(if self.viewer.open {
                                    "− Activity"
                                } else {
                                    "+ Activity"
                                })
                                .clicked()
                            {
                                self.viewer.open = !self.viewer.open
                            }
                            if ui.link("Open logs").clicked() {
                                self.page = 8
                            }
                            ui.separator();
                            ui.label(&self.status);
                        });
                        for op in self.operation.iter().chain(self.geo.active.iter()) {
                            op.draw(ui, self.viewer.open)
                        }
                        if self.viewer.open || self.operation.is_some() || self.geo.active.is_some()
                        {
                            for row in self
                                .log
                                .recent(4)
                                .into_iter()
                                .filter(|r| r.severity != "DEBUG")
                                .take(if self.viewer.open { 3 } else { 1 })
                            {
                                ui.horizontal_wrapped(|ui| {
                                    ui.colored_label(
                                        theme::status_color(ui, &row.severity),
                                        &row.severity,
                                    );
                                    ui.monospace(&row.timestamp);
                                    ui.label(format!(
                                        "{} · {} {}",
                                        row.module, row.description, row.target
                                    ));
                                });
                            }
                        }
                    });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .inner_margin(if compact { 14 } else { 24 })
                    .fill(if self.dark && !self.vpn {
                        theme::BG
                    } else {
                        ctx.style().visuals.window_fill
                    }),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::both()
                    .id_salt(self.page)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width().max(if self.page == 0 {
                            400.
                        } else {
                            540.
                        }));
                        self.page(ui)
                    })
                    .inner
            })
            .inner
            .map_err(|e| {
                let message = format!("{e:#}");
                if self.status != message {
                    self.log
                        .emit("ui", "ERROR", PAGES[self.page], &message, "", "");
                }
                e
            })
    }
}
// Headless egui smoke check for the packaged Windows binary. No external probes or policy edits.
pub fn startup_check() -> Result<()> {
    let mut app = App::new()?;
    let ctx = egui::Context::default();
    let start = std::time::Instant::now();
    while app.pending.is_some() {
        app.poll(&ctx)?;
        ensure!(
            start.elapsed() < Duration::from_secs(30),
            "Startup read timed out"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    for vpn in [false, true] {
        app.vpn = vpn;
        for (dark, size) in [
            (true, egui::vec2(1280., 720.)),
            (false, egui::vec2(780., 530.)),
        ] {
            app.dark = dark;
            for page in 0..PAGES.len() {
                app.page = page;
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                };
                let mut result = Ok(());
                let frame = ctx.run(input, |ctx| {
                    theme::apply(ctx, dark);
                    result = app.draw_window(ctx);
                });
                result?;
                ensure!(
                    !frame.shapes.is_empty(),
                    "No frame output for {}",
                    PAGES[page]
                );
            }
        }
    }
    Ok(())
}

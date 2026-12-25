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
use egui_plot::{Plot, Points};
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, BTreeSet},
    net::IpAddr,
    sync::mpsc::{self, Receiver},
    time::Duration,
};
const PAGES: [&str; 8] = [
    "Dashboard",
    "Server explorer",
    "Route analyzer",
    "DNS lab",
    "Route comparison",
    "Server picker",
    "Test history",
    "Settings",
];
const MINT: Color32 = Color32::from_rgb(77, 223, 191);
const GOLD: Color32 = Color32::from_rgb(246, 180, 90);
type Presets = BTreeMap<String, BTreeSet<String>>;
enum Event {
    Stored(i64),
    Refresh(String),
    Inventory(Vec<(Rule, String)>),
}
pub struct App {
    db: Connection,
    page: usize,
    status: String,
    pending: Option<Receiver<Result<Event>>>,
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
        let reports = store::history(&db)?;
        Ok(Self {
            page: 0,
            status: "Ready · no live test in progress".into(),
            pending: None,
            dark: store::get(&db, "dark")?.unwrap_or(true),
            rows: store::endpoints(&db)?,
            latest: store::latest(&db)?,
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
        })
    }
    fn job(&mut self, task: impl FnOnce() -> Result<Event> + Send + 'static) {
        if self.pending.is_some() {
            self.status = "Wait for the running job to finish".into();
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.status = "Measuring…".into();
        std::thread::spawn(move || {
            let _ = tx.send(task());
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
            match result? {
                Event::Stored(id) => {
                    self.reports = store::history(&self.db)?;
                    self.show = id;
                    self.status = format!("Saved test #{id}")
                }
                Event::Refresh(msg) => {
                    self.latest = msg;
                    self.rows = store::endpoints(&self.db)?;
                    self.status = "Steam configuration retrieved".into();
                    self.plan = None
                }
                Event::Inventory(v) => {
                    self.inventory = v;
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
        self.job(|| {
            let raw = discovery::fetch()?;
            Ok(Event::Refresh(store::cache(&mut store::open()?, &raw)?))
        })
    }
    fn dashboard(&mut self, ui: &mut Ui) {
        let countries = self
            .rows
            .iter()
            .map(|r| &r.country)
            .filter(|s| s.as_str() != "Unknown")
            .collect::<BTreeSet<_>>();
        let pops = self.rows.iter().map(|r| &r.code).collect::<BTreeSet<_>>();
        ui.horizontal_wrapped(|ui| {
            for (label, n) in [
                ("ENDPOINTS", self.rows.len()),
                ("REGIONS", pops.len()),
                ("COUNTRIES", countries.len()),
                ("TESTS", self.reports.len()),
            ] {
                ui.vertical(|ui| {
                    ui.set_min_width(122.);
                    ui.weak(label);
                    ui.label(RichText::new(n.to_string()).monospace().size(31.).strong());
                });
            }
        });
        ui.separator();
        ui.label(&self.latest);
        ui.horizontal(|ui| {
            if ui.button("Refresh Steam SDR").clicked() {
                self.refresh()
            }
            if ui.button("Browse endpoints").clicked() {
                self.page = 1
            }
        });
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
        ui.add_space(16.);
        ui.heading("Recent tests");
        for (id, r) in self.reports.iter().take(5) {
            if ui
                .link(format!("#{id}   {}   {}", r.time, r.title))
                .clicked()
            {
                self.show = *id;
                self.page = 6
            }
        }
        if let Some(route) = self.reports.iter().flat_map(|v| &v.1.routes).next() {
            ui.separator();
            route_view(ui, route)
        }
    }
    fn explorer(&mut self, ui: &mut Ui) {
        ui.label(&self.latest);
        ui.hyperlink(discovery::SOURCE);
        ui.horizontal_wrapped(|ui| {
            if ui.button("Refresh").clicked() {
                self.refresh()
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("IP, country, region or name"),
            );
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
        for r in visible {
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
                    ui.monospace(r.label());
                });
            });
        }
    }
    fn analyzer(&mut self, ui: &mut Ui) -> Result<()> {
        ui.horizontal_wrapped(|ui| {
            ui.label("Destination IP");
            if ui.text_edit_singleline(&mut self.ip).changed() {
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
        if ui.button("Run diagnostic").clicked() {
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
            self.job(move || {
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
        ui.label("Resolve a hostname independently. Steam SDR IPs bypass this step. System uses combined OS lookup without TTL.");
        ui.horizontal(|ui| {
            ui.label("Hostname");
            ui.text_edit_singleline(&mut self.host);
        });
        let mut remove = None;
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
            self.profiles.remove(i);
        }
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
        let run = ui.button("Benchmark DNS").clicked();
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
            self.job(move || {
                let mut r = Report {
                    time: crate::now(),
                    title: format!("DNS · {host}"),
                    ..Default::default()
                };
                r.dns = dns::bench(&host, &profiles, c.count, c.timeout)?;
                let (_, ips, varies) = dns::comparison(&r.dns);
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
            });
        }
        self.current(ui)
    }
    fn current(&mut self, ui: &mut Ui) -> Result<()> {
        if let Some((id, r)) = self.reports.iter().find(|v| v.0 == self.show) {
            ui.separator();
            ui.heading(format!("#{id}   {}", r.title));
            ui.weak(&r.time);
            for kind in ["csv", "json", "md", "html"] {
                if ui.small_button(format!("Export {kind}")).clicked() {
                    self.status = format!("Saved {}", export::write(r, kind)?.display())
                }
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
                ui.push_id(i, |ui| route_view(ui, v));
            }
        }
        Ok(())
    }
    fn history(&mut self, ui: &mut Ui) -> Result<()> {
        for (id, r) in &self.reports {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        *id == self.show,
                        format!("#{id}   {}   {}", r.time, r.title),
                    )
                    .clicked()
                {
                    self.show = *id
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
            ui.text_edit_singleline(&mut self.preset);
        });
        if ui.button("Save selection").clicked() {
            ensure!(!self.preset.trim().is_empty(), "Name the profile first");
            self.presets
                .insert(self.preset.clone(), self.selected.clone());
            store::set(&self.db, "presets", &self.presets)?;
        }
        let mut forget = None;
        for (name, keys) in &self.presets {
            ui.horizontal(|ui| {
                if ui.button(format!("Load {name}")).clicked() {
                    self.selected = keys.clone();
                    self.preset = name.clone()
                }
                if ui.small_button("Delete preset").clicked() {
                    forget = Some(name.clone())
                }
            });
        }
        if let Some(name) = forget {
            self.presets.remove(&name);
            store::set(&self.db, "presets", &self.presets)?;
        }
        ui.separator();
        ui.heading("Windows Firewall");
        ui.label("Rules apply to outbound UDP for all programs. Inspection reads the local inventory against Windows. Refresh after elevation. Reachability remains inconclusive.");
        if ui.button("Inspect Windows rules").clicked() {
            self.job(|| Ok(Event::Inventory(firewall::inspect(&store::open()?)?)))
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
                firewall::request(&self.db, &p)?;
                self.status =
                    "Waiting for elevated helper. Inspect rules again after it completes.".into();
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
                    ui.colored_label(GOLD, "Stale endpoint");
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
        match self.page {
            0 => self.dashboard(ui),
            1 => self.explorer(ui),
            2 => self.analyzer(ui)?,
            3 => self.lab(ui)?,
            4 => self.comparisons(ui),
            5 => self.picker(ui)?,
            6 => self.history(ui)?,
            _ => {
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
            }
        }
        Ok(())
    }
}
fn persist(r: Report) -> Result<Event> {
    Ok(Event::Stored(store::save(&store::open()?, &r)?))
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
fn route_view(ui: &mut Ui, r: &Route) {
    ui.label(&r.interface);
    ui.strong(r.summary());
    ui.weak("Missing replies at a hop can reflect filtering. Only destination replies establish delivery.");
    let points: Vec<[f64; 2]> = r
        .hops
        .iter()
        .filter_map(|h| h.stats().map(|s| [h.ttl as f64, s.avg]))
        .collect();
    if !points.is_empty() {
        Plot::new("hop-rtt")
            .height(174.)
            .include_y(0.)
            .x_axis_label("Probe TTL")
            .y_axis_label("Mean ms")
            .show(ui, |p| p.points(Points::new(points).color(MINT).radius(4.)));
    }
    egui::Grid::new("hops")
        .striped(true)
        .spacing([16., 8.])
        .show(ui, |ui| {
            for name in [
                "TTL",
                "Observed addresses",
                "Replies",
                "Min / avg / max ms",
                "Missing",
            ] {
                ui.strong(name);
            }
            ui.end_row();
            for h in &r.hops {
                ui.monospace(h.ttl.to_string());
                ui.monospace(
                    h.addresses()
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                )
                .on_hover_text(h.names.join("\n"));
                let stats = h.stats();
                ui.label(format!(
                    "{}/{}",
                    stats.as_ref().map_or(0, |s| s.count),
                    h.samples.len()
                ));
                ui.monospace(stats.map_or("Unavailable".into(), |s| {
                    format!("{:.1} / {:.1} / {:.1}", s.min, s.avg, s.max)
                }));
                let warning = h.missing() > 0.
                    && r.hops
                        .iter()
                        .any(|v| v.ttl > h.ttl && v.missing() < h.missing());
                ui.colored_label(
                    if warning {
                        GOLD
                    } else {
                        ui.visuals().text_color()
                    },
                    format!(
                        "{:.0}% {}",
                        h.missing(),
                        if warning {
                            "possible filtering / rate limit"
                        } else {
                            ""
                        }
                    ),
                )
                .on_hover_text(
                    h.samples
                        .iter()
                        .map(|s| s.status.clone())
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
                ui.end_row();
            }
        });
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Err(e) = self.poll(ctx) {
            self.status = format!("Error · {e:#}")
        }
        let mut look = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        if self.dark {
            look.panel_fill = Color32::from_rgb(16, 23, 32);
            look.selection.bg_fill = Color32::from_rgb(22, 87, 84);
            look.hyperlink_color = MINT;
        }
        ctx.set_visuals(look);
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if self.pending.is_some() {
                    ui.spinner();
                }
                ui.label(&self.status);
            });
        });
        egui::SidePanel::left("nav")
            .default_width(188.)
            .show(ctx, |ui| {
                ui.add_space(18.);
                ui.label(
                    RichText::new("CS2  /  NET")
                        .size(23.)
                        .strong()
                        .color(if self.dark { MINT } else { Color32::DARK_GREEN }),
                );
                ui.weak("Network Intelligence");
                ui.add_space(32.);
                for (i, label) in PAGES.iter().enumerate() {
                    ui.add_space(5.);
                    ui.selectable_value(&mut self.page, i, format!("{:02}   {label}", i + 1));
                }
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(16.);
            ui.heading(RichText::new(PAGES[self.page]).size(28.));
            ui.add_space(14.);
            ui.spacing_mut().item_spacing = egui::vec2(10., 9.);
            egui::ScrollArea::both()
                .id_salt(self.page)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width(ui.available_width().max(620.));
                    if let Err(e) = self.page(ui) {
                        self.status = format!("Error · {e:#}")
                    }
                });
        });
    }
}

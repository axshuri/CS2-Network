use anyhow::Result;
use eframe::egui::{self, Ui};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{sync_channel, SyncSender},
        Arc, Mutex,
    },
};
const CAP: usize = 1500;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub timestamp: String,
    pub severity: String,
    pub module: String,
    pub operation: String,
    pub description: String,
    pub target: String,
    pub details: String,
    pub id: String,
}
impl Entry {
    pub fn line(&self) -> String {
        format!(
            "{}  {:7}  {}  {}  {}  {}",
            self.timestamp,
            self.severity,
            self.module,
            self.operation,
            self.description,
            self.target
        )
    }
}
type Buffer = Arc<Mutex<VecDeque<Entry>>>;
#[derive(Clone)]
pub struct Logger {
    items: Buffer,
    tx: SyncSender<Option<Entry>>,
    limit: Arc<AtomicUsize>,
    pub error: Arc<Mutex<Option<String>>>,
}
fn trim(c: &Connection, n: usize) -> Result<()> {
    c.execute("DELETE FROM activity WHERE id <= (SELECT id FROM activity ORDER BY id DESC LIMIT 1 OFFSET ?)",[n as i64])?;
    Ok(())
}
fn worker(
    items: Buffer,
    limit: Arc<AtomicUsize>,
    rx: std::sync::mpsc::Receiver<Option<Entry>>,
) -> Result<()> {
    let c = crate::store::open()?;
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS activity(id INTEGER PRIMARY KEY,body TEXT NOT NULL)",
    )?;
    trim(&c, limit.load(Ordering::Relaxed))?;
    {
        let mut stmt = c.prepare("SELECT body FROM activity ORDER BY id DESC LIMIT 1500")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let old: Vec<Entry> = rows
            .flatten()
            .filter_map(|s| serde_json::from_str(&s).ok())
            .collect();
        let mut locked = items.lock().unwrap();
        for item in old {
            if locked.len() >= CAP {
                break;
            }
            locked.push_front(item)
        }
    }
    for event in rx {
        if let Some(e) = event {
            c.execute(
                "INSERT INTO activity(body) VALUES(?)",
                params![serde_json::to_string(&e)?],
            )?;
        }
        trim(&c, limit.load(Ordering::Relaxed))?;
    }
    Ok(())
}
fn clean(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    if [
        "authorization",
        "bearer ",
        "password",
        "token",
        "api_key",
        "apikey",
        "://",
        "@",
    ]
    .iter()
    .any(|v| lower.contains(*v))
    {
        return "[sensitive value omitted]".into();
    }
    s.chars().filter(|ch| !ch.is_control()).take(480).collect()
}
impl Logger {
    #[cfg(test)]
    pub fn memory() -> Self {
        let (tx, rx) = sync_channel(64);
        std::thread::spawn(move || while rx.recv().is_ok() {});
        Self {
            items: Buffer::default(),
            tx,
            limit: Arc::new(AtomicUsize::new(100)),
            error: Default::default(),
        }
    }
    pub fn new(n: usize) -> Self {
        let (tx, rx) = sync_channel(512);
        let items = Buffer::default();
        let limit = Arc::new(AtomicUsize::new(n.clamp(100, 10000)));
        let error = Arc::new(Mutex::new(None));
        let log = Self {
            items: items.clone(),
            tx,
            limit: limit.clone(),
            error: error.clone(),
        };
        std::thread::spawn(move || {
            if let Err(e) = worker(items, limit, rx) {
                *error.lock().unwrap() = Some(e.to_string())
            }
        });
        log
    }
    pub fn retention(&self, n: usize) {
        self.limit.store(n.clamp(100, 10000), Ordering::Relaxed);
        let _ = self.tx.try_send(None);
    }
    pub fn emit(
        &self,
        op: &str,
        level: &str,
        module: &str,
        desc: &str,
        target: &str,
        details: &str,
    ) {
        let entry = Entry {
            timestamp: crate::now(),
            severity: level.into(),
            module: module.into(),
            operation: op.into(),
            description: clean(desc),
            target: clean(target),
            details: clean(details),
            id: uuid::Uuid::new_v4().to_string(),
        };
        let mut q = self.items.lock().unwrap();
        if q.len() >= CAP {
            q.pop_front();
        }
        q.push_back(entry.clone());
        drop(q);
        if level != "DEBUG" && self.tx.try_send(Some(entry)).is_err() {
            *self.error.lock().unwrap() =
                Some("Log persistence queue unavailable. Recent entries remain in memory.".into())
        }
    }
    pub fn recent(&self, n: usize) -> Vec<Entry> {
        self.items
            .lock()
            .unwrap()
            .iter()
            .rev()
            .take(n)
            .cloned()
            .collect()
    }
}
#[derive(Default)]
pub struct Viewer {
    paused: Option<Vec<Entry>>,
    query: String,
    level: String,
    module: String,
    selected: BTreeSet<String>,
    hidden: BTreeSet<String>,
    pub open: bool,
    confirm: bool,
    page: usize,
}
pub fn render(rows: &[Entry], json: bool) -> Result<String> {
    Ok(if json {
        serde_json::to_string_pretty(rows)?
    } else {
        rows.iter()
            .map(|e| format!("{}  {}", e.line(), e.details))
            .collect::<Vec<_>>()
            .join("\n")
    })
}
impl Viewer {
    pub fn draw(&mut self, ui: &mut Ui, log: &Logger) -> Option<(Vec<Entry>, bool)> {
        let mut output = None;
        let mut rows = self.paused.clone().unwrap_or_else(|| log.recent(CAP));
        rows.reverse();
        let ids: BTreeSet<_> = rows.iter().map(|e| e.id.clone()).collect();
        self.hidden.retain(|i| ids.contains(i));
        self.selected.retain(|i| ids.contains(i));
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.paused.is_some() {
                    "Resume"
                } else {
                    "Pause"
                })
                .clicked()
            {
                self.paused = if self.paused.is_some() {
                    None
                } else {
                    Some(rows.iter().rev().cloned().collect())
                }
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search activity")
                    .desired_width(170.),
            );
            egui::ComboBox::from_id_salt("severity")
                .selected_text(if self.level.is_empty() {
                    "All levels"
                } else {
                    &self.level
                })
                .show_ui(ui, |ui| {
                    for value in ["", "INFO", "DEBUG", "SUCCESS", "WARNING", "ERROR"] {
                        ui.selectable_value(
                            &mut self.level,
                            value.into(),
                            if value.is_empty() {
                                "All levels"
                            } else {
                                value
                            },
                        );
                    }
                });
            egui::ComboBox::from_id_salt("module")
                .selected_text(if self.module.is_empty() {
                    "All modules"
                } else {
                    &self.module
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.module, String::new(), "All modules");
                    for m in rows.iter().map(|e| &e.module).collect::<BTreeSet<_>>() {
                        ui.selectable_value(&mut self.module, m.clone(), m.as_str());
                    }
                });
        });
        let q = self.query.to_lowercase();
        rows.retain(|e| {
            !self.hidden.contains(&e.id)
                && (self.level.is_empty() || self.level == e.severity)
                && (self.module.is_empty() || self.module == e.module)
                && (q.is_empty()
                    || format!("{} {}", e.line(), e.details)
                        .to_lowercase()
                        .contains(&q))
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Copy selected").clicked() {
                ui.ctx().copy_text(
                    rows.iter()
                        .filter(|e| self.selected.contains(&e.id))
                        .map(Entry::line)
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            }
            if ui.button("Clear visible").clicked() {
                self.confirm = true
            }
            if self.confirm {
                if ui.button("Hide these rows").clicked() {
                    self.hidden.extend(rows.iter().map(|e| e.id.clone()));
                    self.confirm = false
                }
                if ui.button("Cancel").clicked() {
                    self.confirm = false
                }
            }
            for json in [false, true] {
                if ui
                    .button(if json { "Export JSON" } else { "Export TXT" })
                    .clicked()
                {
                    output = Some((rows.clone(), json))
                }
            }
            ui.label(format!("{} events", rows.len()));
            const PAGE: usize = 120;
            if self.paused.is_none() {
                self.page = 0;
            }
            if rows.len() > PAGE {
                if ui.button("Older").clicked() {
                    if self.paused.is_none() {
                        self.paused = Some(log.recent(CAP));
                    }
                    self.page += 1;
                }
                if self.page != 0 && ui.button("Newer").clicked() {
                    self.page -= 1;
                }
            }
            self.page = self.page.min(rows.len().saturating_sub(1) / PAGE);
        });
        if let Some(err) = log.error.lock().unwrap().as_ref() {
            ui.label(err);
        }
        if rows.is_empty() {
            ui.weak("No matching activity.");
        }
        egui::ScrollArea::vertical()
            .id_salt("activity")
            .max_height((ui.ctx().screen_rect().height() - 340.).max(190.))
            .stick_to_bottom(self.paused.is_none())
            .show(ui, |ui| {
                let end = rows.len().saturating_sub(self.page * 120);
                for row in &rows[end.saturating_sub(120)..end] {
                    ui.push_id(&row.id, |ui| {
                        ui.horizontal(|ui| {
                            let mut chosen = self.selected.contains(&row.id);
                            if ui.checkbox(&mut chosen, "").changed() {
                                if chosen {
                                    self.selected.insert(row.id.clone());
                                } else {
                                    self.selected.remove(&row.id);
                                }
                            }
                            ui.colored_label(
                                crate::ui_theme::status_color(ui, &row.severity),
                                &row.severity,
                            );
                            ui.collapsing(
                                format!(
                                    "{}  {}  {}  {}",
                                    row.timestamp, row.module, row.description, row.target
                                ),
                                |ui| {
                                    ui.monospace(format!(
                                        "Operation {} · {}",
                                        row.operation, row.details
                                    ));
                                },
                            );
                        });
                    });
                }
            });
        output
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence_limit() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE activity(id INTEGER PRIMARY KEY,body TEXT);INSERT INTO activity(body) VALUES('a'),('b'),('c')").unwrap();
        trim(&c, 2).unwrap();
        assert_eq!(
            c.query_row("SELECT count(*) FROM activity", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            2
        );
    }
    #[test]
    fn safe_export() {
        let log = Logger::memory();
        log.emit(
            "job",
            "INFO",
            "test",
            "Started",
            "example.org",
            "token=private",
        );
        let events = log.recent(5);
        assert_eq!(events.len(), 1);
        assert!(render(&events, false).unwrap().contains("example.org"));
        let data = render(&events, true).unwrap();
        assert!(!data.contains("private"));
        assert_eq!(
            serde_json::from_str::<Vec<Entry>>(&data).unwrap()[0].operation,
            "job"
        );
        assert!(!clean("Bearer secret").contains("secret"));
        assert_eq!(render(&[], true).unwrap(), "[]");
    }
}

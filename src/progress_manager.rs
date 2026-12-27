use crate::activity_logger::Logger;
use anyhow::{ensure, Result};
use eframe::egui::{self, Ui};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Instant,
};
#[derive(Clone)]
pub struct Operation {
    pub id: String,
    pub name: String,
    log: Logger,
    started: Instant,
    state: Arc<Mutex<State>>,
    cancel: Arc<AtomicBool>,
}
struct State {
    stages: Vec<String>,
    index: usize,
    task: String,
    count: Option<(usize, usize)>,
    since: Instant,
    can_cancel: bool,
    skipped: Vec<usize>,
    addresses: Vec<std::net::IpAddr>,
}
thread_local! {static ACTIVE:RefCell<Option<Operation>>=const{RefCell::new(None)};}
impl Operation {
    pub fn new(log: Logger, name: &str, stages: &[&str], can_cancel: bool) -> Self {
        let op = Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            log,
            started: Instant::now(),
            state: Arc::new(Mutex::new(State {
                stages: stages.iter().map(|v| v.to_string()).collect(),
                index: 0,
                task: "Starting".into(),
                count: None,
                since: Instant::now(),
                can_cancel,
                skipped: vec![],
                addresses: vec![],
            })),
            cancel: Arc::new(AtomicBool::new(false)),
        };
        op.log.emit(&op.id, "INFO", name, "Started", "", "");
        op
    }
    pub fn run<T>(&self, job: impl FnOnce() -> Result<T>) -> Result<T> {
        ACTIVE.with(|a| a.replace(Some(self.clone())));
        let result = job();
        ACTIVE.with(|a| a.replace(None));
        let (level, msg) = match &result {
            Ok(_) => ("SUCCESS", "Completed".into()),
            Err(_) if self.cancelled() => ("WARNING", "Canceled".into()),
            Err(e) => ("ERROR", e.to_string()),
        };
        self.log.emit(&self.id, level, &self.name, &msg, "", "");
        result
    }
    pub fn addresses(&self) -> Vec<std::net::IpAddr> {
        std::mem::take(&mut self.state.lock().unwrap().addresses)
    }
    pub fn cancel(&self) {
        if self.state.lock().unwrap().can_cancel {
            self.cancel.store(true, Ordering::Relaxed)
        }
    }
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
    pub fn stage_label(&self) -> String {
        let s = self.state.lock().unwrap();
        format!(
            "{} / {}    {}",
            s.index + 1,
            s.stages.len(),
            s.stages[s.index]
        )
    }
    pub fn draw(&self, ui: &mut Ui, expanded: bool) {
        let s = self.state.lock().unwrap();
        let elapsed = self.started.elapsed().as_secs();
        let mut stop = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(&self.name);
            ui.label(format!(
                "Stage {}/{} · {}",
                s.index + 1,
                s.stages.len(),
                s.stages[s.index]
            ));
            ui.label(&s.task);
            ui.monospace(format!("{:02}:{:02}", elapsed / 60, elapsed % 60));
            if let Some((n, total)) = s.count {
                ui.add(
                    egui::ProgressBar::new(n as f32 / total as f32)
                        .desired_width(140.)
                        .show_percentage(),
                );
                let secs = s.since.elapsed().as_secs_f64();
                if n >= 5 && n < total && secs >= 3. && self.name == "GeoIP" {
                    ui.weak(format!(
                        "Stage ETA ~{:.0}s",
                        secs * (total - n) as f64 / n as f64
                    ));
                }
            } else {
                ui.spinner();
            }
            if s.can_cancel {
                if self.cancelled() {
                    ui.weak("Canceling after current call");
                } else {
                    stop = ui.small_button("Cancel").clicked()
                }
            }
        });
        if expanded {
            if s.stages.len() > 1 {
                ui.add(
                    egui::ProgressBar::new(s.index as f32 / s.stages.len() as f32)
                        .desired_width(230.)
                        .text(format!("{} / {} stages processed", s.index, s.stages.len())),
                );
            }
            ui.horizontal_wrapped(|ui| {
                for (i, name) in s.stages.iter().enumerate() {
                    ui.weak(format!(
                        "{} · {}",
                        name,
                        if s.skipped.contains(&i) {
                            "skipped"
                        } else if i < s.index {
                            "complete"
                        } else if i == s.index {
                            "running"
                        } else {
                            "pending"
                        }
                    ));
                }
            });
        }
        drop(s);
        if stop {
            self.cancel()
        }
    }
}
pub fn event(level: &str, module: &str, msg: &str, target: &str, details: &str) {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            op.log.emit(&op.id, level, module, msg, target, details)
        }
    })
}
pub fn observed(ip: std::net::IpAddr) {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            let mut state = op.state.lock().unwrap();
            if !state.addresses.contains(&ip) {
                state.addresses.push(ip)
            }
        }
    })
}
pub fn checkpoint() -> Result<()> {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            ensure!(!op.cancelled(), "Operation canceled")
        }
        Ok(())
    })
}
pub fn commit() -> Result<()> {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            let mut state = op.state.lock().unwrap();
            ensure!(!op.cancelled(), "Operation canceled");
            state.can_cancel = false;
        }
        Ok(())
    })
}
pub fn stage(name: &str, task: &str) {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            let mut s = op.state.lock().unwrap();
            let i = s.stages.iter().position(|v| v == name).unwrap_or(s.index);
            if s.index != i || s.task != task {
                let previous = s.index;
                if i > previous + 1 {
                    s.skipped.extend(previous + 1..i);
                }
                s.index = i;
                s.since = Instant::now();
                s.task = task.into();
                s.count = None;
                op.log.emit(&op.id, "INFO", &op.name, task, "", name)
            }
        }
    })
}
pub fn update(task: &str, count: Option<(usize, usize)>) {
    ACTIVE.with(|a| {
        if let Some(op) = a.borrow().as_ref() {
            let mut s = op.state.lock().unwrap();
            s.task = task.into();
            s.count = count.filter(|(n, total)| *total > 0 && n <= total)
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_and_cancel() {
        let log = Logger::memory();
        let op = Operation::new(log.clone(), "Test", &["Query", "Save"], true);
        let result = op.run(|| {
            update("test", None);
            assert!(op.state.lock().unwrap().count.is_none());
            update("test", Some((3, 4)));
            assert_eq!(op.state.lock().unwrap().count, Some((3, 4)));
            stage("Save", "Writing");
            assert_eq!(op.state.lock().unwrap().index, 1);
            op.cancel();
            checkpoint()
        });
        assert!(result.is_err());
        assert_eq!(log.recent(1)[0].severity, "WARNING");
        let op = Operation::new(log.clone(), "Store", &["Commit"], true);
        op.run(|| {
            commit()?;
            op.cancel();
            checkpoint()
        })
        .unwrap();
        assert_eq!(log.recent(1)[0].severity, "SUCCESS");
    }
}

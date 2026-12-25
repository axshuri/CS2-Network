use crate::{discovery::Endpoint, store};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::os::windows::ffi::OsStrExt;
use windows::{
    core::{w, BSTR, PCWSTR},
    Win32::{
        Foundation::{HWND, VARIANT_FALSE, VARIANT_TRUE},
        NetworkManagement::WindowsFirewall::*,
        System::Com::*,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};
const PREFIX: &str = "CS2NetworkIntelligence-";
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub endpoint: Endpoint,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Action {
    Block,
    Enable,
    Disable,
    Remove,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Plan {
    pub action: Action,
    pub rules: Vec<Rule>,
}
impl Plan {
    pub fn preview(&self) -> String {
        format!(
            "{:?} · {} rules · outbound UDP · all programs and profiles\n{}",
            self.action,
            self.rules.len(),
            self.rules
                .iter()
                .map(|r| format!("{}  {}  {:?}", r.id, r.endpoint.ip, r.endpoint.ports))
                .collect::<Vec<_>>()
                .join("\n")
        )
    }
}
impl Rule {
    pub fn new(endpoint: Endpoint) -> Self {
        Self {
            id: format!("{PREFIX}{}", uuid::Uuid::new_v4()),
            endpoint,
        }
    }
    fn marker(&self) -> String {
        format!("CS2NetworkIntelligence owned {}", self.id)
    }
    fn ports(&self) -> Result<String> {
        let [a, b] = self.endpoint.ports.context("Missing UDP ports")?;
        ensure!(a > 0 && a <= b, "Invalid UDP range");
        Ok(if a == b {
            a.to_string()
        } else {
            format!("{a}-{b}")
        })
    }
    fn validate(&self) -> Result<()> {
        let uuid = uuid::Uuid::parse_str(self.id.strip_prefix(PREFIX).context("Foreign rule")?)?;
        ensure!(format!("{PREFIX}{uuid}") == self.id, "Invalid rule ID");
        let ip = self.endpoint.ip;
        ensure!(
            !ip.is_unspecified() && !ip.is_multicast() && !ip.is_loopback(),
            "Invalid relay"
        );
        self.ports()?;
        Ok(())
    }
}
fn audit(c: &Connection, event: &str) -> Result<()> {
    c.execute(
        "INSERT INTO audit(stamp,event) VALUES(?,?)",
        params![crate::now(), event],
    )?;
    Ok(())
}
pub fn inventory(c: &Connection) -> Result<Vec<Rule>> {
    let mut stmt = c.prepare("SELECT id,body FROM rules")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    rows.map(|item| {
        let (id, v) = item?;
        Ok(Rule {
            id,
            endpoint: serde_json::from_str(&v)?,
        })
    })
    .collect()
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn connect() -> Result<(Apartment, INetFwRules)> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let guard = Apartment;
        let policy: INetFwPolicy2 = CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER)?;
        Ok((guard, policy.Rules()?))
    }
}
fn lookup(rules: &INetFwRules, r: &Rule) -> Result<Option<INetFwRule>> {
    r.validate()?;
    unsafe {
        let rule = match rules.Item(&BSTR::from(r.id.as_str())) {
            Ok(v) => v,
            Err(e) if e.code().0 as u32 == 0x80070002 => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let remote = rule.RemoteAddresses()?.to_string();
        let (addr, mask) = remote.split_once('/').unwrap_or((&remote, ""));
        let mask_ok = if r.endpoint.ip.is_ipv4() {
            matches!(mask, "" | "32" | "255.255.255.255")
        } else {
            matches!(mask, "" | "128")
        };
        ensure!(
            rule.Name()?.to_string() == r.id
                && rule.Description()?.to_string() == r.marker()
                && rule.Protocol()? == 17
                && rule.Direction()? == NET_FW_RULE_DIR_OUT
                && rule.Action()? == NET_FW_ACTION_BLOCK
                && mask_ok
                && addr.parse::<std::net::IpAddr>()? == r.endpoint.ip
                && rule.RemotePorts()?.to_string() == r.ports()?
                && rule.Profiles()? == i32::MAX,
            "Ownership or scope mismatch. Refusing operation."
        );
        Ok(Some(rule))
    }
}
pub fn inspect(c: &Connection) -> Result<Vec<(Rule, String)>> {
    let (_guard, rules) = connect()?;
    let list = inventory(c)?;
    let total = list.len();
    list.into_iter()
        .enumerate()
        .map(|(i, r)| {
            crate::progress_manager::checkpoint()?;
            crate::progress_manager::update(
                &format!("Inspecting {}", r.endpoint.ip),
                Some((i, total)),
            );
            let status = match lookup(&rules, &r) {
                Ok(Some(v)) => {
                    if unsafe { v.Enabled()? }.as_bool() {
                        "Enabled".into()
                    } else {
                        "Disabled".into()
                    }
                }
                Ok(None) => "Missing".into(),
                Err(e) => format!("Unverified: {e}"),
            };
            Ok((r, status))
        })
        .collect()
}
fn change(c: &Connection, rules: &INetFwRules, r: &Rule, action: Action) -> Result<()> {
    let old = lookup(rules, r)?;
    let name = BSTR::from(r.id.as_str());
    unsafe {
        match action {
            Action::Block => {
                ensure!(old.is_none(), "Rule already exists");
                let rule: INetFwRule = CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER)?;
                rule.SetName(&name)?;
                rule.SetDescription(&BSTR::from(r.marker().as_str()))?;
                rule.SetProtocol(17)?;
                rule.SetRemoteAddresses(&BSTR::from(r.endpoint.ip.to_string().as_str()))?;
                rule.SetRemotePorts(&BSTR::from(r.ports()?.as_str()))?;
                rule.SetProfiles(i32::MAX)?;
                rule.SetDirection(NET_FW_RULE_DIR_OUT)?;
                rule.SetAction(NET_FW_ACTION_BLOCK)?;
                rule.SetEnabled(VARIANT_TRUE)?;
                // Commit ownership before mutation so interrupted writes can be reconciled.
                c.execute(
                    "INSERT INTO rules VALUES(?,?)",
                    params![r.id, serde_json::to_string(&r.endpoint)?],
                )?;
                rules.Add(&rule)?;
            }
            Action::Enable | Action::Disable => {
                old.context("Rule missing")?
                    .SetEnabled(if action == Action::Enable {
                        VARIANT_TRUE
                    } else {
                        VARIANT_FALSE
                    })?
            }
            Action::Remove => {
                if old.is_some() {
                    rules.Remove(&name)?
                }
            }
        }
        let current = lookup(rules, r)?;
        if action == Action::Remove {
            ensure!(current.is_none(), "Rule still present");
            c.execute("DELETE FROM rules WHERE id=?", [&r.id])?;
        } else {
            ensure!(
                current.context("Readback missing")?.Enabled()?.as_bool()
                    == (action != Action::Disable),
                "Readback mismatch"
            )
        }
    }
    Ok(())
}
pub fn request(c: &Connection, p: &Plan) -> Result<()> {
    ensure!(!p.rules.is_empty(), "Nothing selected");
    for r in &p.rules {
        r.validate()?
    }
    let id = uuid::Uuid::new_v4().to_string();
    store::set(c, &id, p)?;
    audit(c, &format!("Requested {}", p.preview()))?;
    let path: Vec<u16> = std::env::current_exe()?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let args: Vec<u16> = format!("--firewall {id}")
        .encode_utf16()
        .chain([0])
        .collect();
    let result = unsafe {
        ShellExecuteW(
            HWND::default(),
            w!("runas"),
            PCWSTR(path.as_ptr()),
            PCWSTR(args.as_ptr()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        c.execute("DELETE FROM preferences WHERE key=?", [&id])?;
        anyhow::bail!("Elevation canceled or unavailable")
    }
    let key = format!("fw-progress-{id}");
    let started = std::time::Instant::now();
    let mut last = 0;
    let mut applying = false;
    loop {
        if let Some((count, state)) = store::get::<(usize, String)>(c, &key)? {
            if !applying {
                crate::progress_manager::stage("Apply", "Processing firewall plan");
                applying = true;
            }
            crate::progress_manager::update("Rules processed", Some((count, p.rules.len())));
            if count > last {
                crate::progress_manager::event(
                    "INFO",
                    "Firewall",
                    &format!("{count} rules processed"),
                    "",
                    "See separate audit for readback",
                );
                last = count;
            }
            if state != "running" {
                c.execute("DELETE FROM preferences WHERE key=?", [&key])?;
                ensure!(state == "ok", "{state}");
                break;
            }
        }
        ensure!(
            started.elapsed().as_secs() < 900,
            "Helper status unavailable. Inspect inventory before retrying."
        );
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    Ok(())
}
pub fn elevated(id: &str) -> Result<()> {
    uuid::Uuid::parse_str(id)?;
    let result = apply_plan(id);
    let status = match &result {
        Ok(_) => "ok".to_string(),
        Err(e) => format!("{e:#}"),
    };
    let c = store::open()?;
    let key = format!("fw-progress-{id}");
    let count = store::get::<(usize, String)>(&c, &key)?.map_or(0, |v| v.0);
    store::set(&c, &key, &(count, status))?;
    result
}
fn apply_plan(id: &str) -> Result<()> {
    uuid::Uuid::parse_str(id)?;
    let c = store::open()?;
    let plan: Plan = store::get(&c, id)?.context("No pending plan for this Windows user")?;
    ensure!(
        c.execute("DELETE FROM preferences WHERE key=?", [id])? == 1,
        "Already consumed"
    );
    let known = inventory(&c)?;
    let endpoints = store::endpoints(&c)?;
    for r in &plan.rules {
        r.validate()?;
        if plan.action == Action::Block {
            ensure!(
                endpoints.contains(&r.endpoint),
                "Discovery changed. Refresh preview."
            )
        } else {
            ensure!(
                known
                    .iter()
                    .any(|k| k.id == r.id && k.endpoint == r.endpoint),
                "Rule outside inventory"
            )
        }
    }
    let prompt: Vec<u16> = format!("Confirm Windows Firewall changes?\n{}", plan.preview())
        .encode_utf16()
        .chain([0])
        .collect();
    if unsafe {
        MessageBoxW(
            HWND::default(),
            PCWSTR(prompt.as_ptr()),
            w!("CS2 Network Intelligence"),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        )
    } != IDYES
    {
        audit(&c, "Canceled by user")?;
        anyhow::bail!("Firewall operation canceled by user");
    }
    let (_guard, rules) = connect()?;
    let mut failures = 0;
    let key = format!("fw-progress-{id}");
    store::set(&c, &key, &(0usize, "running"))?;
    for (i, r) in plan.rules.iter().enumerate() {
        audit(&c, &format!("Begin {:?} {}", plan.action, r.id))?;
        let result = change(&c, &rules, r, plan.action);
        audit(
            &c,
            &format!(
                "{:?} {} {result:?} · connectivity inconclusive",
                plan.action, r.id
            ),
        )?;
        store::set(&c, &key, &(i + 1, "running"))?;
        if result.is_err() {
            failures += 1
        }
    }
    ensure!(failures==0,"{failures} changes failed. Inspect inventory and audit. Successful changes remain in effect.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ownership() {
        let mut r = Rule::new(Endpoint {
            ip: "192.0.2.1".parse().unwrap(),
            ports: Some([10, 8]),
            code: String::new(),
            country: String::new(),
            continent: String::new(),
            description: String::new(),
        });
        assert!(r.validate().is_err());
        r.endpoint.ports = Some([8, 10]);
        assert!(r.validate().is_ok());
        r.id = "foreign".into();
        assert!(r.validate().is_err())
    }
}

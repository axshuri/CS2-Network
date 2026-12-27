use crate::{
    discovery::{self, Endpoint},
    dns::Observation,
    route::Route,
};
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Report {
    pub title: String,
    pub time: String,
    pub routes: Vec<Route>,
    pub dns: Vec<Observation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relays: Vec<crate::relay_summary::Entry>,
    pub notes: Vec<String>,
}
pub fn open() -> Result<Connection> {
    let c = Connection::open(crate::folder()?.join("network.sqlite3"))?;
    init(&c)?;
    Ok(c)
}
fn init(c: &Connection) -> Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS snapshots(id INTEGER PRIMARY KEY,seen TEXT,revision TEXT,source TEXT,raw BLOB,changes TEXT);
CREATE TABLE IF NOT EXISTS endpoints(key TEXT PRIMARY KEY,code TEXT,ip TEXT,low INTEGER,high INTEGER,seen TEXT,body TEXT);
CREATE TABLE IF NOT EXISTS history(id INTEGER PRIMARY KEY AUTOINCREMENT,body TEXT);
CREATE TABLE IF NOT EXISTS preferences(key TEXT PRIMARY KEY,body TEXT);
CREATE TABLE IF NOT EXISTS rules(id TEXT PRIMARY KEY,body TEXT);
CREATE TABLE IF NOT EXISTS audit(id INTEGER PRIMARY KEY,stamp TEXT,event TEXT);")?;
    Ok(())
}
pub fn get<T: DeserializeOwned>(c: &Connection, key: &str) -> Result<Option<T>> {
    let value: Option<String> = c
        .query_row("SELECT body FROM preferences WHERE key=?", [key], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(value.map(|s| serde_json::from_str(&s)).transpose()?)
}
pub fn set(c: &Connection, key: &str, v: &impl Serialize) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO preferences VALUES(?,?)",
        params![key, serde_json::to_string(v)?],
    )?;
    Ok(())
}
pub fn endpoints(c: &Connection) -> Result<Vec<Endpoint>> {
    let mut stmt = c.prepare("SELECT body FROM endpoints ORDER BY code,ip")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    rows.map(|s| Ok(serde_json::from_str(&s?)?)).collect()
}
pub fn latest(c: &Connection) -> Result<String> {
    Ok(c.query_row("SELECT seen||' · revision '||revision||' · '||changes FROM snapshots ORDER BY id DESC LIMIT 1",[],|r|r.get(0)).optional()?.unwrap_or_else(||"Refresh to discover relays".into()))
}
pub fn cache(c: &mut Connection, raw: &[u8]) -> Result<String> {
    crate::progress_manager::checkpoint()?;
    crate::progress_manager::stage("Parse", "Parsing relay addresses and location labels");
    let (revision, rows) = discovery::parse(raw)?;
    let total = rows.len();
    crate::progress_manager::event(
        "SUCCESS",
        "Discovery",
        &format!("{total} endpoints identified"),
        "",
        &revision,
    );
    crate::progress_manager::stage("Database", "Updating endpoint cache");
    let seen = crate::now();
    let tx = c.transaction()?;
    let mut old: BTreeMap<_, _> = endpoints(&tx)?.into_iter().map(|r| (r.key(), r)).collect();
    let (mut added, mut edited) = (0, 0);
    tx.execute("DELETE FROM endpoints", [])?;
    for (i, r) in rows.into_iter().enumerate() {
        crate::progress_manager::checkpoint()?;
        crate::progress_manager::update("Writing endpoint rows", Some((i, total)));
        match old.remove(&r.key()) {
            None => added += 1,
            Some(p) if p != r => edited += 1,
            _ => (),
        }
        tx.execute(
            "INSERT INTO endpoints VALUES(?,?,?,?,?,?,?)",
            params![
                r.key(),
                r.code,
                r.ip.to_string(),
                r.ports.map(|x| x[0]),
                r.ports.map(|x| x[1]),
                seen,
                serde_json::to_string(&r)?
            ],
        )?;
    }
    let changes = format!("+{added} / -{} / {edited} metadata changes", old.len());
    tx.execute(
        "INSERT INTO snapshots(seen,revision,source,raw,changes) VALUES(?,?,?,?,?)",
        params![seen, revision, discovery::SOURCE, raw, changes],
    )?;
    crate::progress_manager::commit()?;
    tx.commit()?;
    latest(c)
}
pub fn save(c: &Connection, r: &Report) -> Result<i64> {
    c.execute(
        "INSERT INTO history(body) VALUES(?)",
        [serde_json::to_string(r)?],
    )?;
    Ok(c.last_insert_rowid())
}
pub fn history(c: &Connection) -> Result<Vec<(i64, Report)>> {
    let total: usize = c.query_row("SELECT COUNT(*) FROM history", [], |r| r.get(0))?;
    let mut stmt = c.prepare("SELECT id,body FROM history ORDER BY id DESC")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
    rows.enumerate()
        .map(|(i, item)| {
            crate::progress_manager::update("Reading saved measurements", Some((i, total)));
            let (id, v) = item?;
            Ok((id, serde_json::from_str(&v)?))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence() {
        let mut c = Connection::open_in_memory().unwrap();
        init(&c).unwrap();
        cache(
            &mut c,
            br#"{"pops":{"test":{"relays":[{"ipv4":"192.0.2.1"}]}}}"#,
        )
        .unwrap();
        assert!(cache(&mut c, b"{}").is_err());
        assert_eq!(endpoints(&c).unwrap().len(), 1);
        let id = save(&c, &Report::default()).unwrap();
        assert_eq!(history(&c).unwrap()[0].0, id);
    }
}

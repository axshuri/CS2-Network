use crate::{discovery::Endpoint, route::Mode, store::Report};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Measurements {
    pub tcp_runs: usize,
    pub tcp_connected: usize,
    pub tcp_samples: usize,
    pub tcp_mean_ms: Option<f64>,
    pub traces: usize,
    pub reached: usize,
    pub last_trace_hops: Option<u8>,
    pub last_trace_time: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub endpoint: Endpoint,
    pub saved: Measurements,
}

pub fn country(name: &str) -> &str {
    match name {
        "USA" => "United States",
        other => other,
    }
}

#[derive(Clone, Default)]
pub struct Scope {
    pub all_listings: bool,
    pub excluded: BTreeSet<String>,
}
impl Scope {
    fn representative_rows(&self, entries: Vec<Entry>) -> Vec<Entry> {
        let mut groups = BTreeMap::new();
        for entry in entries {
            let name = country(&entry.endpoint.country);
            if name == "Unknown" || self.excluded.contains(name) {
                continue;
            }
            let key = name.to_owned();
            let rank = |e: &Entry| {
                (
                    e.saved.tcp_runs + e.saved.traces,
                    e.saved.tcp_connected + e.saved.reached,
                )
            };
            if groups.get(&key).is_none_or(|old| rank(&entry) > rank(old)) {
                groups.insert(key, entry);
            }
        }
        groups.into_values().collect()
    }
}
pub fn summarize(rows: &[Endpoint], history: &[(i64, Report)], scope: &Scope) -> Report {
    let mut by_ip = BTreeMap::new();
    for row in rows {
        by_ip.entry(row.ip).or_insert_with(Measurements::default);
    }
    // History is newest first. A trace length is only meaningful for a reached destination.
    for route in history.iter().flat_map(|(_, r)| &r.routes) {
        let Some(m) = by_ip.get_mut(&route.ip) else {
            continue;
        };
        let destination = route.hops.iter().find(|h| h.reached());
        match route.config.mode {
            Mode::Tcp => {
                m.tcp_runs += 1;
                m.tcp_connected += usize::from(destination.is_some());
                for ms in route
                    .hops
                    .iter()
                    .flat_map(|h| &h.samples)
                    .filter(|s| s.reached)
                    .filter_map(|s| s.ms)
                {
                    m.tcp_samples += 1;
                    let avg = m.tcp_mean_ms.get_or_insert(0.);
                    *avg += (ms - *avg) / m.tcp_samples as f64;
                }
            }
            Mode::Trace => {
                m.traces += 1;
                m.reached += usize::from(destination.is_some());
                if m.last_trace_time.is_none() {
                    m.last_trace_time = Some(route.time.clone());
                    m.last_trace_hops = destination.map(|h| h.ttl);
                }
            }
            _ => {}
        }
    }

    let listings = rows
        .iter()
        .map(|e| Entry {
            endpoint: e.clone(),
            saved: by_ip[&e.ip].clone(),
        })
        .collect();
    let relays: Vec<Entry> = if scope.all_listings {
        listings
    } else {
        scope.representative_rows(listings)
    };
    let ips = relays
        .iter()
        .map(|r| r.endpoint.ip)
        .collect::<BTreeSet<_>>();
    let v4 = ips.iter().filter(|ip| ip.is_ipv4()).count();
    let tcp = ips.iter().filter(|ip| by_ip[*ip].tcp_runs > 0).count();
    let traces = ips.iter().filter(|ip| by_ip[*ip].traces > 0).count();
    let title = if scope.all_listings {
        format!("Relay check - {} unique IPs", ips.len())
    } else {
        format!("Relay check - {} countries", relays.len())
    };
    let mut notes=vec![
        format!("{} listings / {} unique IPs / {v4} IPv4 / {} IPv6",relays.len(),ips.len(),ips.len()-v4),
        format!("Saved TCP results for {tcp} IPs / Saved ICMP traces for {traces} IPs"),
        "Directory refreshed. Measurements use local history by IP across all ports. No new probes were sent.".into()
    ];
    if !scope.all_listings {
        notes.push("One listing per selected country, favoring the most saved runs. Unknown locations are omitted.".into());
        if relays.is_empty() {
            notes.push(
                "No matching countries. Reset the country selection or choose all listings.".into(),
            );
        }
    }
    Report {
        title,
        time: crate::now(),
        notes,
        relays,
        ..Default::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_history_is_unknown() {
        let (_,rows)=crate::discovery::parse(br#"{"pops":{"aa":{"relays":[{"ipv4":"192.0.2.1"}]},"bb":{"relays":[{"ipv4":"192.0.2.1"}]}}}"#).unwrap();
        let report = summarize(
            &rows,
            &[],
            &Scope {
                all_listings: true,
                ..Default::default()
            },
        );
        assert_eq!(report.relays.len(), 2);
        assert!(report.title.contains("1 unique"));
        assert_eq!(report.relays[0].saved.tcp_mean_ms, None);
        let old: Report =
            serde_json::from_str(r#"{"title":"","time":"","routes":[],"dns":[],"notes":[]}"#)
                .unwrap();
        assert!(old.relays.is_empty());
        let mut rows = rows;
        rows[0].country = "USA".into();
        rows[1].country = "United States".into();
        let mut scope = Scope::default();
        assert_eq!(summarize(&rows, &[], &scope).relays.len(), 1);
        scope.excluded.insert("United States".into());
        assert!(summarize(&rows, &[], &scope).relays.is_empty());
    }
}

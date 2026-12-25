use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, net::IpAddr, time::Duration};
pub const SOURCE: &str = "https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid=730";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Endpoint {
    pub code: String,
    pub description: String,
    pub country: String,
    pub continent: String,
    pub ip: IpAddr,
    pub ports: Option<[u16; 2]>,
}
impl Endpoint {
    pub fn key(&self) -> String {
        format!("{}|{}|{:?}", self.code, self.ip, self.ports)
    }
    pub fn label(&self) -> String {
        format!(
            "{} · {} · {} · {}",
            self.code,
            self.description,
            self.ip,
            self.ports
                .map(|[a, b]| format!("{a}-{b}"))
                .unwrap_or("unknown ports".into())
        )
    }
}
fn geography(desc: &str) -> (String, String) {
    let label = desc
        .strip_suffix(')')
        .and_then(|d| d.rsplit_once('('))
        .map_or(desc, |p| p.1)
        .trim();
    let continent = match label {
        "Netherlands" | "Poland" | "Germany" | "Austria" | "France" | "Sweden" | "Finland"
        | "United Kingdom" | "Spain" | "Norway" | "Denmark" | "Italy" | "Portugal" | "Romania"
        | "Luxembourg" => "Europe",
        "China"
        | "India"
        | "Singapore"
        | "Japan"
        | "Hong Kong"
        | "South Korea"
        | "United Arab Emirates"
        | "Indonesia"
        | "Malaysia"
        | "Saudi Arabia"
        | "Taiwan" => "Asia",
        "Canada" | "USA" | "United States" | "Mexico" => "North America",
        "Brazil" | "Chile" | "Argentina" | "Peru" | "Colombia" => "South America",
        "Australia" | "New Zealand" => "Oceania",
        "South Africa" | "Egypt" => "Africa",
        _ => return ("Unknown".into(), "Unknown".into()),
    };
    (label.into(), continent.into())
}
fn range(v: &Value) -> Option<[u16; 2]> {
    let [a, b] = v.as_array()?.as_slice() else {
        return None;
    };
    let a = u16::try_from(a.as_u64()?).ok()?;
    let b = u16::try_from(b.as_u64()?).ok()?;
    (a > 0 && a <= b).then_some([a, b])
}
pub fn parse(raw: &[u8]) -> Result<(String, Vec<Endpoint>)> {
    let data: Value = serde_json::from_slice(raw)?;
    let mut all = BTreeMap::new();
    for (code, pop) in data["pops"]
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("Missing pops map"))?
    {
        let description = pop["desc"].as_str().unwrap_or("Unknown");
        let (country, continent) = geography(description);
        for item in pop["relays"].as_array().into_iter().flatten() {
            for field in ["ipv4", "ipv6"] {
                let Some(ip) = item[field].as_str().and_then(|s| s.parse::<IpAddr>().ok()) else {
                    continue;
                };
                if ip.is_ipv4() != (field == "ipv4")
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || ip.is_loopback()
                {
                    continue;
                }
                let row = Endpoint {
                    code: code.clone(),
                    description: description.into(),
                    country: country.clone(),
                    continent: continent.clone(),
                    ip,
                    ports: range(&item["port_range"]),
                };
                all.insert(row.key(), row);
            }
        }
    }
    ensure!(
        !all.is_empty(),
        "No usable relays. Previous cache retained."
    );
    Ok((
        data.get("revision")
            .map_or("Unknown".into(), Value::to_string),
        all.into_values().collect(),
    ))
}
pub fn fetch() -> Result<Vec<u8>> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?
        .get(SOURCE)
        .send()?
        .error_for_status()?
        .bytes()?
        .to_vec())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_families() {
        let (_,rows)=parse(br#"{"pops":{"xx":{"desc":"Example (Japan)","relays":[{"ipv4":"192.0.2.1","ipv6":"2001:db8::1","port_range":[1,20]},{"ipv4":"bad"},{"ipv4":"192.0.2.2","port_range":[65536,1]}]}}}"#).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].country, "Japan");
        assert!(rows.iter().any(|r| r.ip.is_ipv6()));
        assert_eq!(rows.iter().filter(|r| r.ports.is_none()).count(), 1);
        assert!(parse(b"{}").is_err());
        assert_eq!(geography("Nowhere").0, "Unknown");
    }
}

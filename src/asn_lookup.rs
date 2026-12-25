use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Network {
    pub asn: String,
    pub organization: String,
    pub isp: String,
    pub prefix: String,
    pub registry: String,
}
pub fn field(v: &Value, key: &str) -> String {
    v[key]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(120)
        .collect()
}
pub fn parse(v: &Value) -> Network {
    let conn = &v["connection"];
    let num = conn["asn"]
        .as_u64()
        .or_else(|| v["asn"].as_str()?.trim_start_matches("AS").parse().ok());
    Network {
        asn: num
            .filter(|n| *n > 0 && *n <= u32::MAX as u64)
            .map(|n| format!("AS{n}"))
            .unwrap_or_default(),
        organization: field(if conn.is_object() { conn } else { v }, "org"),
        isp: field(conn, "isp"),
        prefix: field(v, "network"),
        registry: field(v, "registry"),
    }
}

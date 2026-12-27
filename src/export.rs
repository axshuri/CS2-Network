use crate::store::Report;
use anyhow::Result;
use std::path::PathBuf;
fn render(r: &Report, kind: &str) -> Result<String> {
    let json = serde_json::to_string_pretty(r)?;
    let mut summary = r.routes.iter().map(|v| v.summary()).collect::<Vec<_>>();
    if !r.dns.is_empty() {
        summary.push(crate::dns::comparison(&r.dns).0)
    }
    let summary = summary.join("\n\n");
    Ok(match kind{
"json"=>json,
"md"=>format!("# CS2 Network Intelligence\n\n{summary}\n\n~~~~json\n{json}\n~~~~\n"),
"html"=>format!("<!doctype html><meta charset=utf-8><title>CS2 diagnostics</title><style>body{{background:#101820;color:#dcf7ed;font:15px monospace;margin:4%;}}pre{{white-space:pre-wrap}}</style><h1>CS2 Network Intelligence</h1><pre>{}</pre>",format!("{summary}\n\n{json}").replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")),
"csv"=>{
let mut w=csv::Writer::from_writer(vec![]);w.write_record(["time","protocol","target","resolver","ttl_or_hop","ms","status","detail_json"])?;
for entry in &r.relays{
let m=&entry.saved;
w.write_record([r.time.clone(),"SDR history".into(),entry.endpoint.ip.to_string(),safe(&entry.endpoint.code),m.last_trace_hops.map(|n|n.to_string()).unwrap_or_default(),m.tcp_mean_ms.map(|n|n.to_string()).unwrap_or_default(),format!("TCP {}/{}; trace {}/{}",m.tcp_connected,m.tcp_runs,m.reached,m.traces),serde_json::to_string(entry)?])?;
}
for d in &r.dns{w.write_record([d.time.clone(),format!("{:?}",d.profile.protocol),safe(&d.host),safe(&d.profile.name),d.kind.clone(),d.elapsed.to_string(),safe(d.error.as_deref().unwrap_or("ok")),serde_json::to_string(d)?])?;}
for v in &r.routes{for h in &v.hops{for s in &h.samples{w.write_record([s.time.clone(),format!("{:?}",v.config.mode),v.ip.to_string(),String::new(),h.ttl.to_string(),s.ms.map(|x|x.to_string()).unwrap_or_default(),safe(&s.status),serde_json::to_string(&(s,&v.config,&v.interface,&h.names))?])?;}}}
String::from_utf8(w.into_inner()?)?
}
_=>anyhow::bail!("Unknown format")
})
}
fn safe(s: &str) -> String {
    if s.trim_start().starts_with(['=', '+', '-', '@']) {
        format!("'{s}")
    } else {
        s.into()
    }
}
pub fn write(r: &Report, kind: &str) -> Result<PathBuf> {
    let path = crate::folder()?.join(format!("diagnostic-{}.{kind}", uuid::Uuid::new_v4()));
    std::fs::write(&path, render(r, kind)?)?;
    Ok(path)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats() {
        let r = Report {
            title: "<script>".into(),
            ..Default::default()
        };
        for kind in ["csv", "md", "json", "html"] {
            let s = render(&r, kind).unwrap();
            assert!(!s.is_empty());
            if kind == "html" {
                assert!(!s.contains("<script>"))
            }
        }
    }
}

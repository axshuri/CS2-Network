use crate::{
    activity_logger::Logger,
    asn_lookup::{self, field, Network},
    ip_classifier::classify,
    progress_manager::{self as pm, Operation},
};
use anyhow::{ensure, Result};
use eframe::egui;
use reqwest::blocking::Client;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    net::IpAddr,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};
#[derive(Default, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Off,
    #[default]
    IpWho,
    IpApi,
}
impl Provider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Disabled",
            Self::IpWho => "ipwho.is",
            Self::IpApi => "ipapi.co",
        }
    }
    fn url(self, ip: IpAddr) -> Result<String> {
        ensure!(classify(ip).eligible(), "Non-public IP excluded");
        Ok(match self {
            Self::Off => anyhow::bail!("Disabled"),
            Self::IpWho => format!("https://ipwho.is/{ip}"),
            Self::IpApi => format!("https://ipapi.co/{ip}/json/"),
        })
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metadata {
    pub country: String,
    pub code: String,
    pub region: String,
    pub city: String,
    pub coordinates: Option<(f64, f64)>,
    pub source: String,
    pub time: String,
    pub network: Network,
}
fn iso(code: &str) -> bool {
    const ISO:&str="AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS YE YT ZA ZM ZW";
    ISO.split_ascii_whitespace().any(|v| v == code)
}
fn parse(provider: Provider, ip: IpAddr, v: &Value) -> Result<Metadata> {
    ensure!(
        v["success"] != false
            && v["error"] != true
            && field(v, "ip").parse::<IpAddr>().ok() == Some(ip),
        "No matching GeoIP response"
    );
    let code = field(v, "country_code").to_ascii_uppercase();
    let coords = v["latitude"]
        .as_f64()
        .zip(v["longitude"].as_f64())
        .filter(|(a, b)| a.abs() <= 90. && b.abs() <= 180.);
    let country = field(
        v,
        if provider == Provider::IpApi {
            "country_name"
        } else {
            "country"
        },
    );
    let network = asn_lookup::parse(v);
    ensure!(
        !country.is_empty() || !network.asn.is_empty() || coords.is_some(),
        "No location or network details"
    );
    Ok(Metadata {
        country,
        code: if iso(&code) { code } else { String::new() },
        city: field(v, "city"),
        region: field(v, "region"),
        coordinates: coords,
        network,
        time: crate::now(),
        source: provider.label().into(),
    })
}
fn init(c: &Connection) -> Result<()> {
    c.execute_batch("CREATE TABLE IF NOT EXISTS geo_cache(key TEXT PRIMARY KEY,expires INTEGER,body TEXT);
DELETE FROM geo_cache WHERE expires<=unixepoch();
DELETE FROM geo_cache WHERE key IN (SELECT key FROM geo_cache ORDER BY expires DESC LIMIT -1 OFFSET 4096);")?;
    Ok(())
}
fn cached(c: &Connection, key: &str) -> Result<Option<Metadata>> {
    let value: Option<String> = c
        .query_row(
            "SELECT body FROM geo_cache WHERE key=? AND expires>unixepoch()",
            [key],
            |r| r.get(0),
        )
        .optional()?;
    Ok(value.map(|s| serde_json::from_str(&s)).transpose()?)
}
fn put(c: &Connection, key: &str, v: &Metadata) -> Result<()> {
    c.execute(
        "INSERT OR REPLACE INTO geo_cache VALUES(?,unixepoch()+86400,?)",
        params![key, serde_json::to_string(v)?],
    )?;
    Ok(())
}
fn read(client: &Client, url: String) -> Result<Vec<u8>> {
    let mut data = vec![];
    client
        .get(url)
        .send()?
        .error_for_status()?
        .take(65536)
        .read_to_end(&mut data)?;
    Ok(data)
}
fn flag(client: &Client, code: &str) -> Result<egui::ColorImage> {
    ensure!(iso(code), "No flag");
    let url = format!("https://flagcdn.com/w40/{}.png", code.to_ascii_lowercase());
    let mut reader = image::ImageReader::with_format(
        std::io::Cursor::new(read(client, url)?),
        image::ImageFormat::Png,
    );
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(80);
    limits.max_image_height = Some(100);
    reader.limits(limits);
    let img = reader.decode()?.into_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    ))
}
type Reply = (IpAddr, Result<Metadata>, Option<egui::ColorImage>);
pub struct Service {
    pub provider: Provider,
    pub active: Option<Operation>,
    rx: Option<Receiver<Result<Reply>>>,
    waiting: BTreeSet<IpAddr>,
    inflight: BTreeSet<IpAddr>,
    pub results: BTreeMap<IpAddr, Result<Metadata, String>>,
    pub icons: BTreeMap<String, egui::TextureHandle>,
    attempted: BTreeSet<String>,
    last: Option<Instant>,
    log: Logger,
}
impl Service {
    pub fn new(log: Logger, provider: Provider) -> Self {
        Self {
            log,
            provider,
            active: None,
            rx: None,
            waiting: BTreeSet::new(),
            inflight: BTreeSet::new(),
            results: BTreeMap::new(),
            icons: BTreeMap::new(),
            attempted: BTreeSet::new(),
            last: None,
        }
    }
    pub fn reset(&mut self, provider: Provider) {
        if let Some(op) = &self.active {
            op.cancel()
        }
        self.waiting.clear();
        self.inflight.clear();
        self.results.clear();
        self.provider = provider;
        self.attempted.clear();
    }
    pub fn enqueue(&mut self, ip: IpAddr) {
        if self.provider != Provider::Off
            && classify(ip).eligible()
            && !self.inflight.contains(&ip)
            && !self.results.contains_key(&ip)
        {
            self.waiting.insert(ip);
        }
    }
    pub fn status(&self, ip: IpAddr) -> &str {
        if !classify(ip).eligible() {
            return "Local classification only";
        }
        if self.provider == Provider::Off {
            return "External lookup disabled";
        }
        match self.results.get(&ip) {
            Some(Ok(_)) => "Approximate metadata",
            Some(Err(e)) => e,
            None if self.waiting.contains(&ip) || self.inflight.contains(&ip) => "Looking up…",
            None => "Not requested",
        }
    }
    pub fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.rx {
            ctx.request_repaint_after(Duration::from_millis(100));
            loop {
                match rx.try_recv() {
                    Ok(Ok((ip, r, img))) => {
                        if self.active.as_ref().is_some_and(|op| op.cancelled()) {
                            continue;
                        }
                        if let Ok(v) = &r {
                            if !v.code.is_empty() {
                                self.attempted.insert(v.code.clone());
                            }
                            if let Some(image) = img {
                                self.icons.insert(
                                    v.code.clone(),
                                    ctx.load_texture(&v.code, image, egui::TextureOptions::LINEAR),
                                );
                            }
                        }
                        if self.results.len() >= 4096 {
                            self.results.pop_first();
                        }
                        self.results
                            .insert(ip, r.map_err(|e| format!("Unavailable · {e}")));
                    }
                    Ok(Err(e)) => {
                        if self.active.as_ref().is_some_and(|op| op.cancelled()) {
                            self.waiting.clear();
                            continue;
                        }
                        for ip in &self.inflight {
                            self.results
                                .entry(*ip)
                                .or_insert_with(|| Err(e.to_string()));
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => return,
                    Err(_) => break,
                }
            }
            self.rx = None;
            self.active = None;
            self.inflight.clear();
            self.last = Some(Instant::now());
        }
        if self.waiting.is_empty() || self.provider == Provider::Off {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let batch = std::mem::take(&mut self.waiting);
        self.inflight = batch.clone();
        let op = Operation::new(self.log.clone(), "GeoIP", &["GeoIP + ASN"], true);
        self.active = Some(op.clone());
        let p = self.provider;
        let mut seen = self.attempted.clone();
        let mut last = self.last;
        ctx.request_repaint_after(Duration::from_millis(100));
        std::thread::spawn(move || {
            let result = op.run(|| {
                let c = crate::store::open()?;
                init(&c)?;
                let client = Client::builder()
                    .timeout(Duration::from_secs(5))
                    .redirect(reqwest::redirect::Policy::none())
                    .build()?;
                let total = batch.len();
                let mut failures = 0;
                for (i, ip) in batch.into_iter().enumerate() {
                    pm::checkpoint()?;
                    pm::update(&format!("{} · {ip}", p.label()), Some((i, total)));
                    let url = p.url(ip)?;
                    let response = (|| -> Result<Metadata> {
                        if let Some(entry) = cached(&c, &url)? {
                            pm::event("DEBUG", "GeoIP", "Cache hit", &ip.to_string(), p.label());
                            return Ok(entry);
                        }
                        if failures >= 3 {
                            anyhow::bail!("Provider paused after three consecutive failures")
                        }
                        if let Some(t) = last {
                            while t.elapsed() < Duration::from_millis(1200) {
                                pm::checkpoint()?;
                                std::thread::sleep(Duration::from_millis(60))
                            }
                        }
                        pm::checkpoint()?;
                        last = Some(Instant::now());
                        pm::event(
                            "INFO",
                            "GeoIP",
                            "Requesting network metadata",
                            &ip.to_string(),
                            p.label(),
                        );
                        let v = parse(
                            p,
                            ip,
                            &serde_json::from_slice(&read(&client, url.clone())?)?,
                        )?;
                        put(&c, &url, &v)?;
                        Ok(v)
                    })();
                    pm::checkpoint()?;
                    let image = match &response {
                        Ok(m) => {
                            failures = 0;
                            pm::event(
                                "SUCCESS",
                                "GeoIP",
                                "Network metadata available",
                                &ip.to_string(),
                                &format!("{} {}", m.country, m.network.asn),
                            );
                            if iso(&m.code) && seen.insert(m.code.clone()) {
                                flag(&client, &m.code).ok()
                            } else {
                                None
                            }
                        }
                        Err(_) => {
                            failures += 1;
                            if failures <= 3 {
                                pm::event(
                                    "WARNING",
                                    "GeoIP",
                                    "Provider unavailable",
                                    &ip.to_string(),
                                    p.label(),
                                )
                            }
                            None
                        }
                    };
                    tx.send(Ok((ip, response, image)))
                        .map_err(|_| anyhow::anyhow!("Window closed"))?;
                    pm::update("Addresses processed", Some((i + 1, total)));
                }
                Ok(())
            });
            if let Err(e) = result {
                let _ = tx.send(Err(e));
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn privacy() {
        for ip in [
            "10.0.0.1",
            "192.0.2.1",
            "100.64.0.1",
            "2001:db8::1",
            "fc00::1",
        ] {
            assert!(Provider::IpWho.url(ip.parse().unwrap()).is_err())
        }
        assert!(iso("DE") && !iso("XX"));
    }
    #[test]
    fn mock_cache() {
        let c = Connection::open_in_memory().unwrap();
        init(&c).unwrap();
        let v = serde_json::json!({"ip":"192.0.2.2","country_code":"DE","country":"Germany","connection":{"asn":64496}});
        let m = parse(Provider::IpWho, "192.0.2.2".parse().unwrap(), &v).unwrap();
        put(&c, "mock", &m).unwrap();
        assert_eq!(cached(&c, "mock").unwrap().unwrap().network.asn, "AS64496");
        c.execute("UPDATE geo_cache SET expires=0", []).unwrap();
        assert!(cached(&c, "mock").unwrap().is_none());
        assert!(parse(Provider::IpWho, "192.0.2.2".parse().unwrap(), &Value::Null).is_err());
    }
}

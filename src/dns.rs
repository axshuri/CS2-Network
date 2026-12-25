use anyhow::{ensure, Result};
use hickory_proto::{
    op::{Message, MessageType, Query, ResponseCode},
    rr::{Name, RData, RecordType},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket},
    time::{Duration, Instant},
};
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Transport {
    System,
    Udp,
    Tcp,
    Https,
    Tls,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub ip: String,
    pub host: String,
    pub protocol: Transport,
    pub enabled: bool,
}
pub fn defaults() -> Vec<Profile> {
    [
        ("System", "", ""),
        ("Google", "8.8.8.8", "dns.google"),
        ("Cloudflare", "1.1.1.1", "cloudflare-dns.com"),
        ("Quad9", "9.9.9.9", "dns.quad9.net"),
        ("OpenDNS", "208.67.222.222", ""),
    ]
    .into_iter()
    .map(|(name, ip, host)| Profile {
        name: name.into(),
        ip: ip.into(),
        host: host.into(),
        protocol: if ip.is_empty() {
            Transport::System
        } else {
            Transport::Udp
        },
        enabled: true,
    })
    .collect()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub profile: Profile,
    pub time: String,
    pub host: String,
    pub kind: String,
    pub round: u8,
    pub timeout: u32,
    pub elapsed: f64,
    pub answers: Vec<(IpAddr, Option<u32>)>,
    pub error: Option<String>,
    pub timed_out: bool,
}
type Answers = Vec<(IpAddr, Option<u32>)>;
fn framed(mut s: impl Read + Write, q: &[u8]) -> Result<Vec<u8>> {
    s.write_all(&u16::try_from(q.len())?.to_be_bytes())?;
    s.write_all(q)?;
    s.flush()?;
    let mut len = [0; 2];
    s.read_exact(&mut len)?;
    let mut data = vec![0; u16::from_be_bytes(len) as usize];
    s.read_exact(&mut data)?;
    Ok(data)
}
fn wire(p: &Profile, q: &[u8], timeout: Duration) -> Result<Vec<u8>> {
    let ip: IpAddr = p.ip.parse()?;
    let port = match p.protocol {
        Transport::Tls => 853,
        Transport::Https => 443,
        _ => 53,
    };
    let dest = SocketAddr::new(ip, port);
    match p.protocol {
        Transport::Udp => {
            let s = UdpSocket::bind(if ip.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" })?;
            s.connect(dest)?;
            s.set_read_timeout(Some(timeout))?;
            s.send(q)?;
            let mut buf = vec![0; 65535];
            let n = s.recv(&mut buf)?;
            buf.truncate(n);
            Ok(buf)
        }
        Transport::Tcp | Transport::Tls => {
            let stream = TcpStream::connect_timeout(&dest, timeout)?;
            stream.set_read_timeout(Some(timeout))?;
            stream.set_write_timeout(Some(timeout))?;
            if p.protocol == Transport::Tls {
                ensure!(!p.host.is_empty(), "TLS server name required");
                framed(
                    native_tls::TlsConnector::new()?
                        .connect(&p.host, stream)
                        .map_err(|e| anyhow::anyhow!("{e}"))?,
                    q,
                )
            } else {
                framed(stream, q)
            }
        }
        Transport::Https => {
            ensure!(
                !p.host.is_empty()
                    && p.host
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || ".-".contains(c)),
                "Valid HTTPS server name required"
            );
            let client = reqwest::blocking::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .resolve(&p.host, dest)
                .timeout(timeout)
                .build()?;
            Ok(client
                .post(format!("https://{}/dns-query", p.host))
                .header("Accept", "application/dns-message")
                .header("Content-Type", "application/dns-message")
                .body(q.to_vec())
                .send()?
                .error_for_status()?
                .bytes()?
                .to_vec())
        }
        Transport::System => anyhow::bail!("System resolution uses OS API"),
    }
}
fn decode(q: &Message, bytes: &[u8]) -> Result<Answers> {
    let msg = Message::from_vec(bytes)?;
    ensure!(
        msg.id() == q.id()
            && msg.message_type() == MessageType::Response
            && msg.queries() == q.queries(),
        "Unmatched DNS response"
    );
    ensure!(!msg.truncated(), "Truncated response. Retry TCP.");
    ensure!(
        msg.response_code() == ResponseCode::NoError,
        "DNS {:?}",
        msg.response_code()
    );
    let query = &q.queries()[0];
    let mut owner = query.name().clone();
    for _ in 0..16 {
        let mut answers = Vec::new();
        let mut next = None;
        for r in msg
            .answers()
            .iter()
            .filter(|r| r.name() == &owner && r.dns_class() == query.query_class())
        {
            let addr = match r.data() {
                Some(RData::A(a)) if query.query_type() == RecordType::A => IpAddr::V4(a.0),
                Some(RData::AAAA(a)) if query.query_type() == RecordType::AAAA => IpAddr::V6(a.0),
                Some(RData::CNAME(n)) => {
                    next = Some(n.0.clone());
                    continue;
                }
                _ => continue,
            };
            answers.push((addr, Some(r.ttl())));
        }
        if !answers.is_empty() || next.is_none() {
            return Ok(answers);
        }
        owner = next.unwrap();
    }
    anyhow::bail!("Alias chain too long")
}
fn query(p: &Profile, host: &str, kind: RecordType, timeout: Duration) -> Result<Answers> {
    if p.protocol == Transport::System {
        let h = host.to_owned();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(
                (h.as_str(), 0)
                    .to_socket_addrs()
                    .map(|it| it.map(|a| (a.ip(), None)).collect::<Answers>()),
            );
        });
        return Ok(rx
            .recv_timeout(timeout)
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::TimedOut))??);
    }
    let mut msg = Message::new();
    msg.set_id(rand::random())
        .set_recursion_desired(true)
        .add_query(Query::query(Name::from_ascii(host)?, kind));
    decode(&msg, &wire(p, &msg.to_vec()?, timeout)?)
}
pub fn bench(
    host: &str,
    profiles: &[Profile],
    count: u8,
    timeout: u32,
) -> Result<Vec<Observation>> {
    ensure!(
        host.parse::<IpAddr>().is_err() && !host.trim().is_empty(),
        "Use a DNS hostname. Static SDR addresses bypass DNS."
    );
    Name::from_ascii(host)?;
    let mut out = vec![];
    let total = count as usize
        * profiles
            .iter()
            .filter(|p| p.enabled)
            .map(|p| {
                if p.protocol == Transport::System {
                    1usize
                } else {
                    2
                }
            })
            .sum::<usize>();
    crate::progress_manager::stage("DNS", "Querying selected resolvers");
    for round in 1..=count {
        for p in profiles.iter().filter(|p| p.enabled) {
            for kind in [RecordType::A, RecordType::AAAA] {
                crate::progress_manager::checkpoint()?;
                crate::progress_manager::update(
                    &format!("{host} · {} · round {round}", p.name),
                    Some((out.len(), total)),
                );
                let time = crate::now();
                let start = Instant::now();
                let result = query(p, host, kind, Duration::from_millis(timeout.into()));
                let elapsed = start.elapsed().as_secs_f64() * 1000.;
                let timed_out = result.as_ref().err().is_some_and(|e| {
                    e.downcast_ref::<std::io::Error>().is_some_and(|io| {
                        matches!(
                            io.kind(),
                            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                        )
                    }) || e
                        .downcast_ref::<reqwest::Error>()
                        .is_some_and(|r| r.is_timeout())
                });
                let error = result.as_ref().err().map(|e| e.to_string());
                crate::progress_manager::event(
                    if error.is_some() { "WARNING" } else { "DEBUG" },
                    "DNS",
                    &format!("{:?} query · round {round}", p.protocol),
                    host,
                    &format!(
                        "{} · {:?} · {} ms · {}",
                        p.name,
                        kind,
                        start.elapsed().as_millis(),
                        error.as_deref().unwrap_or("response")
                    ),
                );
                out.push(Observation {
                    profile: p.clone(),
                    time,
                    host: host.into(),
                    kind: if p.protocol == Transport::System {
                        "OS combined".into()
                    } else {
                        kind.to_string()
                    },
                    round,
                    timeout,
                    elapsed,
                    answers: result.unwrap_or_default(),
                    error,
                    timed_out,
                });
                if p.protocol == Transport::System {
                    break;
                }
            }
        }
    }
    ensure!(!out.is_empty(), "Select a resolver");
    crate::progress_manager::update("Queries complete", Some((out.len(), total)));
    Ok(out)
}
pub fn provider_stats(rows: &[Observation]) -> Vec<String> {
    let mut groups = BTreeMap::<(&str, &str), Vec<&Observation>>::new();
    for r in rows {
        groups
            .entry((&r.profile.name, &r.kind))
            .or_default()
            .push(r);
    }
    groups.into_iter().map(|((name,kind),samples)|{
        let valid:Vec<_>=samples.iter().filter(|s|s.error.is_none()).collect();
        let variants=valid.iter().map(|s|s.answers.iter().map(|v|v.0).collect::<BTreeSet<_>>()).collect::<BTreeSet<_>>().len();
        let mean=if valid.is_empty(){"unavailable".into()}else{format!("{:.1} ms",valid.iter().map(|s|s.elapsed).sum::<f64>()/valid.len() as f64)};
        format!("{name} · {kind} · {}/{} successful · {} timeouts · mean {mean} · {variants} distinct answer sets",valid.len(),samples.len(),samples.iter().filter(|s|s.timed_out).count())
    }).collect()
}
pub fn comparison(rows: &[Observation]) -> (String, BTreeSet<IpAddr>, bool) {
    let mut sets = BTreeMap::<(&str, u8), BTreeSet<IpAddr>>::new();
    let mut providers = BTreeSet::new();
    for r in rows {
        providers.insert(&r.profile.name);
        sets.entry((&r.profile.name, r.round))
            .or_default()
            .extend(r.answers.iter().map(|a| a.0));
    }
    let unique = sets.values().collect::<BTreeSet<_>>();
    let varies = rows.iter().all(|r| r.error.is_none())
        && sets
            .iter()
            .any(|((_, round), a)| sets.iter().any(|((_, other), b)| other == round && a != b));
    let text = if rows.iter().any(|r| r.error.is_some()) {
        "Incomplete answers. Cannot establish equality."
    } else if providers.len() < 2 {
        "Single provider"
    } else if unique.len() == 1 {
        "Identical observed address sets"
    } else if varies {
        "Address sets vary between resolvers within a round"
    } else {
        "Identical within each round. Answers changed over time."
    };
    let ips = sets.into_values().flatten().collect();
    (
        format!(
            "{text} · {} timeouts · {} failures",
            rows.iter().filter(|r| r.timed_out).count(),
            rows.iter().filter(|r| r.error.is_some()).count()
        ),
        ips,
        varies,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parsed_ttl() {
        let mut q = Message::new();
        let n = Name::from_ascii("example.org.").unwrap();
        q.add_query(Query::query(n.clone(), RecordType::A));
        let mut a = q.clone();
        a.set_message_type(MessageType::Response).add_answer(
            hickory_proto::rr::Record::from_rdata(
                n,
                42,
                RData::A(hickory_proto::rr::rdata::A::new(192, 0, 2, 1)),
            ),
        );
        assert_eq!(decode(&q, &a.to_vec().unwrap()).unwrap()[0].1, Some(42));
        assert!(decode(&q, &[0]).is_err());
    }
    #[test]
    fn same_ip() {
        let mut rows: Vec<_> = defaults()
            .into_iter()
            .take(2)
            .map(|p| Observation {
                profile: p,
                time: String::new(),
                host: "example.org".into(),
                kind: "A".into(),
                round: 1,
                timeout: 500,
                elapsed: 2.,
                answers: vec![("192.0.2.1".parse().unwrap(), None)],
                error: None,
                timed_out: false,
            })
            .collect();
        assert!(comparison(&rows).0.contains("Identical"));
        let mut second = rows.clone();
        for sample in &mut second {
            sample.round = 2;
            sample.answers = vec![("192.0.2.2".parse().unwrap(), Some(25))];
        }
        rows.extend(second);
        assert!(!comparison(&rows).2);
        rows[1].answers.clear();
        assert!(comparison(&rows).0.contains("vary"));
        assert!(comparison(&rows).2);
        rows[1].error = Some("timeout".into());
        rows[1].timed_out = true;
        assert!(!comparison(&rows).2);
    }
}

use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use socket2::{Domain, Socket, Type};
use std::{
    collections::BTreeSet,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket},
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{GetLastError, HANDLE},
    NetworkManagement::IpHelper::*,
    Networking::WinSock::*,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Mode {
    Trace,
    Echo,
    Udp,
    Tcp,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub mode: Mode,
    pub timeout: u32,
    pub count: u8,
    pub hops: u8,
    pub port: u16,
    pub reverse: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Trace,
            timeout: 850,
            count: 3,
            hops: 25,
            port: 443,
            reverse: false,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub time: String,
    pub from: Option<IpAddr>,
    pub ms: Option<f64>,
    pub status: String,
    pub reached: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hop {
    pub ttl: u8,
    pub samples: Vec<Sample>,
    pub names: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Route {
    pub ip: IpAddr,
    pub config: Config,
    pub interface: String,
    #[serde(default)]
    pub gateway: Option<IpAddr>,
    pub hops: Vec<Hop>,
    pub duration_ms: u64,
    pub time: String,
}
#[derive(Debug, Default)]
pub struct Stats {
    pub min: f64,
    pub avg: f64,
    pub max: f64,
    pub count: usize,
}
impl Hop {
    pub fn stats(&self) -> Option<Stats> {
        let v: Vec<_> = self.samples.iter().filter_map(|s| s.ms).collect();
        (!v.is_empty()).then(|| Stats {
            min: v.iter().copied().fold(f64::INFINITY, f64::min),
            max: v.iter().copied().fold(0., f64::max),
            avg: v.iter().sum::<f64>() / v.len() as f64,
            count: v.len(),
        })
    }
    pub fn addresses(&self) -> BTreeSet<IpAddr> {
        self.samples.iter().filter_map(|s| s.from).collect()
    }
    pub fn missing(&self) -> f64 {
        100. * self.samples.iter().filter(|s| s.ms.is_none()).count() as f64
            / self.samples.len().max(1) as f64
    }
    pub fn reached(&self) -> bool {
        self.samples.iter().any(|s| s.reached)
    }
}
impl Route {
    pub fn summary(&self) -> String {
        let final_hop = self.hops.iter().find(|h| h.reached());
        let last = self
            .hops
            .iter()
            .rev()
            .find(|h| h.stats().is_some())
            .map(|h| format!("{:?}", h.addresses()))
            .unwrap_or("none".into());
        let unstable = self.hops.iter().filter(|h| h.addresses().len() > 1).count();
        let final_text = if let Some(h) = final_hop {
            let times: Vec<_> = h
                .samples
                .iter()
                .filter(|s| s.reached)
                .filter_map(|s| s.ms)
                .collect();
            let loss = 100. * (1. - times.len() as f64 / h.samples.len() as f64);
            format!(
                "{} · final {:.2} ms · avg {:.2} · max {:.2} · unsuccessful {:.1}%",
                if matches!(self.config.mode, Mode::Trace | Mode::Udp) {
                    format!("hop {}", h.ttl)
                } else {
                    "direct".into()
                },
                times.last().copied().unwrap_or_default(),
                times.iter().sum::<f64>() / times.len().max(1) as f64,
                times.iter().copied().fold(0., f64::max),
                loss
            )
        } else {
            "Destination unconfirmed · final RTT unavailable".into()
        };
        format!(
            "{} · {:?} · {} · last reply {} · {} variable hops · {} ms elapsed",
            self.ip, self.config.mode, final_text, last, unstable, self.duration_ms
        )
    }
}
fn sockaddr(ip: IpAddr) -> SOCKADDR_INET {
    match ip {
        IpAddr::V4(v) => {
            let mut addr = SOCKADDR_IN {
                sin_family: AF_INET,
                ..Default::default()
            };
            addr.sin_addr.S_un.S_addr = u32::from_ne_bytes(v.octets());
            SOCKADDR_INET { Ipv4: addr }
        }
        IpAddr::V6(v) => {
            let mut addr = SOCKADDR_IN6 {
                sin6_family: AF_INET6,
                ..Default::default()
            };
            addr.sin6_addr.u.Byte = v.octets();
            SOCKADDR_INET { Ipv6: addr }
        }
    }
}
fn address(a: SOCKADDR_INET) -> IpAddr {
    // GetBestRoute2 fills the matching member of SOCKADDR_INET.
    unsafe {
        if a.si_family == AF_INET {
            Ipv4Addr::from(a.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()).into()
        } else {
            Ipv6Addr::from(a.Ipv6.sin6_addr.u.Byte).into()
        }
    }
}
fn local(ip: IpAddr) -> (String, SOCKADDR_INET, Option<IpAddr>) {
    let mut route = MIB_IPFORWARD_ROW2::default();
    let mut src = SOCKADDR_INET::default();
    let result = unsafe { GetBestRoute2(None, 0, None, &sockaddr(ip), 0, &mut route, &mut src) };
    if result.0 != 0 {
        return (
            format!("Route lookup error {}", result.0),
            sockaddr(if ip.is_ipv4() {
                Ipv4Addr::UNSPECIFIED.into()
            } else {
                Ipv6Addr::UNSPECIFIED.into()
            }),
            None,
        );
    }
    let gateway = address(route.NextHop);
    (
        format!(
            "Interface #{} · {} · gateway {}",
            route.InterfaceIndex,
            address(src),
            if gateway.is_unspecified() {
                "on-link".into()
            } else {
                gateway.to_string()
            }
        ),
        src,
        (!gateway.is_unspecified()).then_some(gateway),
    )
}
fn empty() -> Sample {
    Sample {
        time: crate::now(),
        from: None,
        ms: None,
        status: "timeout".into(),
        reached: false,
    }
}
fn reply(ip: IpAddr, from: IpAddr, status: u32, ms: u32) -> Sample {
    let mut s = empty();
    if status == 11010 {
        return s;
    }
    s.status = match status {
        0 => "echo".into(),
        11013 => "TTL expired".into(),
        n => format!("IP status {n}"),
    };
    if !from.is_unspecified() {
        s.from = Some(from);
        if status == 0 || status == 11013 {
            s.ms = Some(ms.into())
        }
    }
    s.reached = status == 0 && from == ip;
    s
}
fn echo(ip: IpAddr, source: &SOCKADDR_INET, ttl: u8, timeout: u32) -> Result<Sample> {
    let mut buf = [0u64; 256];
    let data = [0u8; 16];
    let opts = IP_OPTION_INFORMATION {
        Ttl: ttl,
        ..Default::default()
    };
    // Synchronous calls. Aligned storage outlives the handle and contains at least one reply plus payload.
    unsafe {
        let handle = if ip.is_ipv4() {
            IcmpCreateFile()?
        } else {
            Icmp6CreateFile()?
        };
        let ptr = buf.as_mut_ptr().cast();
        let size = std::mem::size_of_val(&buf) as u32;
        let n = match ip {
            IpAddr::V4(v) => IcmpSendEcho(
                handle,
                u32::from_ne_bytes(v.octets()),
                data.as_ptr().cast(),
                16,
                Some(&opts),
                ptr,
                size,
                timeout,
            ),
            IpAddr::V6(_) => Icmp6SendEcho2(
                handle,
                HANDLE::default(),
                None,
                None,
                &source.Ipv6,
                &sockaddr(ip).Ipv6,
                data.as_ptr().cast(),
                16,
                Some(&opts),
                ptr,
                size,
                timeout,
            ),
        };
        let code = GetLastError().0;
        let _ = IcmpCloseHandle(handle);
        if n == 0 {
            let mut s = empty();
            if code != 11010 && code != 1460 {
                s.status = format!("ICMP error {code}")
            }
            return Ok(s);
        }
        if ip.is_ipv4() {
            let r = &*buf.as_ptr().cast::<ICMP_ECHO_REPLY>();
            Ok(reply(
                ip,
                Ipv4Addr::from(r.Address.to_ne_bytes()).into(),
                r.Status,
                r.RoundTripTime,
            ))
        } else {
            let r = &*buf.as_ptr().cast::<ICMPV6_ECHO_REPLY_LH>();
            let mut octets = [0u8; 16];
            for (i, w) in r.Address.sin6_addr.into_iter().enumerate() {
                octets[2 * i..2 * i + 2].copy_from_slice(&w.to_ne_bytes())
            }
            Ok(reply(
                ip,
                Ipv6Addr::from(octets).into(),
                r.Status,
                r.RoundTripTime,
            ))
        }
    }
}
fn transport(ip: IpAddr, c: &Config, ttl: u8) -> Result<Sample> {
    let mut s = empty();
    let dest = SocketAddr::new(ip, c.port);
    let timeout = Duration::from_millis(c.timeout.into());
    let begin = Instant::now();
    let result = if c.mode == Mode::Tcp {
        TcpStream::connect_timeout(&dest, timeout).map(|_| "connected")
    } else {
        let sock = Socket::new(Domain::for_address(dest), Type::DGRAM, None)?;
        if ip.is_ipv4() {
            sock.set_ttl(ttl.into())?
        } else {
            sock.set_unicast_hops_v6(ttl.into())?
        }
        sock.set_read_timeout(Some(timeout))?;
        sock.connect(&dest.into())?;
        let udp: UdpSocket = sock.into();
        udp.send(&[0])?;
        udp.recv(&mut [0; 2048]).map(|_| "UDP response")
    };
    match result {
        Ok(status) => {
            s.ms = Some(begin.elapsed().as_secs_f64() * 1000.);
            s.from = Some(ip);
            s.status = status.into();
            s.reached = true
        }
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ) =>
        {
            ()
        }
        Err(e) => s.status = e.to_string(),
    }
    Ok(s)
}
pub fn run(ip: IpAddr, c: Config) -> Result<Route> {
    ensure!(
        c.count > 0 && c.hops > 0 && c.timeout > 0 && c.port > 0,
        "Invalid probe configuration"
    );
    let time = crate::now();
    let start = Instant::now();
    crate::progress_manager::checkpoint()?;
    crate::progress_manager::stage("Route", &format!("Measuring {:?} to {ip}", c.mode));
    let (interface, source, gateway) = local(ip);
    let mut hops = Vec::new();
    let trace = matches!(c.mode, Mode::Trace | Mode::Udp);
    for step in 1..=if trace { c.hops } else { 1 } {
        let ttl = if trace { step } else { 128 };
        let mut h = Hop {
            ttl,
            samples: vec![],
            names: vec![],
        };
        for attempt in 0..c.count {
            crate::progress_manager::checkpoint()?;
            crate::progress_manager::update(
                &format!("{ip} · TTL {ttl} · attempt {}/{}", attempt + 1, c.count),
                if trace {
                    None
                } else {
                    Some((attempt as usize, c.count as usize))
                },
            );
            let result = match c.mode {
                Mode::Echo | Mode::Trace => echo(ip, &source, ttl, c.timeout),
                _ => transport(ip, &c, ttl),
            };
            h.samples.push(result.unwrap_or_else(|e| Sample {
                status: e.to_string(),
                ..empty()
            }));
        }
        crate::progress_manager::checkpoint()?;
        if c.reverse {
            for a in h.addresses() {
                crate::progress_manager::checkpoint()?;
                crate::progress_manager::update(&format!("Reverse lookup {a}"), None);
                if let Ok(name) = dns_lookup::lookup_addr(&a) {
                    h.names.push(format!("{a} {name}"))
                }
            }
        }
        let done = h.reached();
        let addresses = h.addresses();
        for a in &addresses {
            crate::progress_manager::observed(*a);
        }
        crate::progress_manager::event(
            if done {
                "SUCCESS"
            } else if addresses.is_empty() {
                "WARNING"
            } else {
                "INFO"
            },
            "Route",
            &format!(
                "TTL {ttl} · {}",
                if addresses.is_empty() {
                    "no identified responder".into()
                } else {
                    format!("{addresses:?}")
                }
            ),
            &ip.to_string(),
            &format!(
                "{} probes · {:.0}% without RTT",
                h.samples.len(),
                h.missing()
            ),
        );
        hops.push(h);
        if done {
            break;
        }
    }
    Ok(Route {
        ip,
        config: c,
        interface,
        gateway,
        hops,
        duration_ms: start.elapsed().as_millis() as u64,
        time,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_address_roundtrip() {
        for text in ["192.0.2.1", "2001:db8::1"] {
            let ip: IpAddr = text.parse().unwrap();
            assert_eq!(address(sockaddr(ip)), ip);
        }
    }
    #[test]
    fn compare_observed_paths() {
        let ip = "192.0.2.1".parse().unwrap();
        let mut a = Route {
            ip,
            config: Config::default(),
            interface: String::new(),
            gateway: None,
            hops: vec![Hop {
                ttl: 1,
                samples: vec![
                    reply(ip, "192.0.2.2".parse().unwrap(), 11013, 7),
                    empty(),
                    reply(ip, "192.0.2.2".parse().unwrap(), 11013, 11),
                ],
                names: vec![],
            }],
            duration_ms: 1,
            time: String::new(),
        };
        let stats = a.hops[0].stats().unwrap();
        assert_eq!((stats.min, stats.avg, stats.max), (7., 9., 11.));
        let b = a.clone();
        a.hops[0].samples[0].from = Some("192.0.2.3".parse().unwrap());
        assert!(crate::compare::routes(&a, &b)
            .iter()
            .any(|line| line.contains("192.0.2.3")));
        a.hops[0].samples = vec![empty()];
        assert!(a.hops[0].stats().is_none());
        assert!(crate::compare::routes(&a, &b)[0].contains("insufficient"));
    }
    #[test]
    fn ttl_is_not_delivery() {
        let ip = "192.0.2.1".parse().unwrap();
        let h = Hop {
            ttl: 1,
            samples: vec![reply(ip, ip, 11013, 0), empty()],
            names: vec![],
        };
        assert_eq!(h.missing(), 50.);
        assert_eq!(h.stats().unwrap().avg, 0.);
        assert!(!h.reached());
        assert!(reply(ip, ip, 11010, 5).ms.is_none());
    }
}

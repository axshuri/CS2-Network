use std::net::IpAddr;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Private,
    Public,
    Loopback,
    LinkLocal,
    Shared,
    Multicast,
    Special,
    GlobalV6,
    UniqueLocal,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Private => "Private Network",
            Self::Public => "Public IPv4",
            Self::Loopback => "Loopback",
            Self::LinkLocal => "Link-local",
            Self::Shared => "Carrier-grade NAT range",
            Self::Multicast => "Multicast",
            Self::Special => "Reserved / special",
            Self::GlobalV6 => "IPv6 global unicast",
            Self::UniqueLocal => "IPv6 unique local",
        }
    }
    pub fn eligible(self) -> bool {
        matches!(self, Self::Public | Self::GlobalV6)
    }
}
// Conservative disclosure policy: exclude special-use blocks even where an anycast exception exists.
pub const fn classify(ip: IpAddr) -> Kind {
    use Kind::*;
    if ip.is_loopback() {
        return Loopback;
    }
    if ip.is_multicast() {
        return Multicast;
    }
    match ip {
        IpAddr::V4(v) => {
            if v.is_private() {
                return Private;
            }
            if v.is_link_local() {
                return LinkLocal;
            }
            match v.octets() {
                [100, 64..=127, _, _] => Shared,
                [0, _, _, _]
                | [192, 0, 0 | 2, _]
                | [192, 31, 196, _]
                | [192, 52, 193, _]
                | [192, 88, 99, _]
                | [192, 175, 48, _]
                | [198, 18..=19, _, _]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
                | [240..=255, _, _, _] => Special,
                _ => Public,
            }
        }
        IpAddr::V6(v) => {
            let [a, b, c, ..] = v.segments();
            if a & 0xfe00 == 0xfc00 {
                return UniqueLocal;
            }
            if a & 0xffc0 == 0xfe80 {
                return LinkLocal;
            }
            if a & 0xe000 != 0x2000
                || a == 0x2002
                || (a == 0x2001 && (b < 0x200 || b == 0xdb8))
                || (a == 0x3fff && b < 0x1000)
                || (a == 0x2620 && b == 0x4f && c == 0x8000)
            {
                Special
            } else {
                GlobalV6
            }
        }
    }
}
// Compile-time privacy invariants run even when test binaries cannot link.
const _: () = {
    use std::net::{Ipv4Addr, Ipv6Addr};
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(10, 1, 1, 2))),
        Kind::Private
    ));
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(172, 31, 255, 255))),
        Kind::Private
    ));
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(192, 168, 0, 1))),
        Kind::Private
    ));
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(100, 127, 255, 255))),
        Kind::Shared
    ));
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 1))),
        Kind::Special
    ));
    assert!(matches!(
        classify(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))),
        Kind::Public
    ));
    assert!(matches!(
        classify(IpAddr::V6(Ipv6Addr::LOCALHOST)),
        Kind::Loopback
    ));
    assert!(matches!(
        classify(IpAddr::V6(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1))),
        Kind::UniqueLocal
    ));
    assert!(matches!(
        classify(IpAddr::V6(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 1))),
        Kind::LinkLocal
    ));
    assert!(matches!(
        classify(IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1))),
        Kind::Special
    ));
    assert!(matches!(
        classify(IpAddr::V6(Ipv6Addr::new(0x2606, 0x4700, 0, 0, 0, 0, 0, 1))),
        Kind::GlobalV6
    ));
};
#[cfg(test)]
mod tests {
    use super::*;
    use Kind::*;
    #[test]
    fn ranges() {
        for (kind,values)in [(Private,"10.0.0.1 172.16.0.1 172.31.255.255 192.168.1.1"),(Shared,"100.64.0.0 100.127.255.255"),(Loopback,"127.0.0.2 ::1"),(LinkLocal,"169.254.1.1 fe80::1 febf::1"),(Special,"192.0.2.1 198.51.100.1 203.0.113.1 0.0.0.0 198.18.0.1 255.255.255.255 2001:db8::1 ::ffff:10.1.2.3 :: 3fff::1 2002::1"),(UniqueLocal,"fc00::1 fd12::1"),(Multicast,"ff02::1 224.1.2.3"),(Public,"8.8.8.8 100.128.0.1 172.32.0.1"),(GlobalV6,"2606:4700:4700::1111")]{for ip in values.split_whitespace(){assert_eq!(classify(ip.parse().unwrap()),kind,"{ip}")}}
    }
}

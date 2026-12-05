use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use url::{Host, Url};

#[derive(Debug, Clone, Default)]
pub struct Addresses {
    allowed_private_literal_addrs: Vec<SocketAddr>,
}

impl Addresses {
    pub fn new(allowed_private_literal_addrs: Vec<SocketAddr>) -> Self {
        Self {
            allowed_private_literal_addrs,
        }
    }

    pub fn may_request_before_dns(&self, url: &Url) -> bool {
        if !matches!(url.scheme(), "http" | "https") {
            return false;
        }
        let ip = match url.host() {
            Some(Host::Domain(_)) => return true,
            Some(Host::Ipv4(ip)) => IpAddr::V4(ip),
            Some(Host::Ipv6(ip)) => IpAddr::V6(ip),
            None => return false,
        };
        is_public(ip)
            || url.port_or_known_default().is_some_and(|port| {
                self.allowed_private_literal_addrs
                    .contains(&SocketAddr::new(ip, port))
            })
    }
}

pub struct PublicOnly;

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let public: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|addr| is_public(addr.ip()))
                .collect();
            if public.is_empty() {
                return Err(format!("{host}이 공개된 IP로 풀리지 않는다").into());
            }
            Ok(Box::new(public.into_iter()) as Addrs)
        })
    }
}

pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let this_network = a == 0;
    let shared_cgnat = a == 100 && (64..128).contains(&b);
    let ietf_protocol_assignments = a == 192 && b == 0 && c == 0;
    let benchmarking = a == 198 && (b == 18 || b == 19);
    let reserved_or_broadcast = a >= 240;
    !(ip.is_unspecified()
        || this_network
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || shared_cgnat
        || ietf_protocol_assignments
        || ip.is_documentation()
        || benchmarking
        || ip.is_multicast()
        || reserved_or_broadcast)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    let segments = ip.segments();
    let global_unicast = segments[0] & 0xe000 == 0x2000;
    if !global_unicast {
        return false;
    }
    match segments[0] {
        0x2001 => {
            let ietf_protocol_assignments = segments[1] < 0x0200;
            let documentation = segments[1] == 0x0db8;
            !(ietf_protocol_assignments || documentation)
        }
        0x2002 => {
            let [a, b] = segments[1].to_be_bytes();
            let [c, d] = segments[2].to_be_bytes();
            let six_to_four_embedded_v4 = Ipv4Addr::new(a, b, c, d);
            is_public_v4(six_to_four_embedded_v4)
        }
        _ => true,
    }
}

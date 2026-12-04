//! 링크 미리보기가 요청해도 되는 주소: http·https이고, 공개된 IP로 가는 주소.
//!
//! 서버 안쪽(루프백, 사설망, 클라우드 메타데이터 `169.254.169.254` 같은 링크 로컬)으로 요청하게 만드는
//! 주소를 막는다. 검사는 두 곳에서 한다.
//!
//! - 주소에 IP를 그대로 쓴 경우: [`Addresses::may_request`]. 처음 주소와 리다이렉트로 옮겨 간 주소마다 본다.
//!   (reqwest는 IP 주소를 DNS 리졸버에 넘기지 않는다.)
//! - 이름(도메인)인 경우: DNS로 푼 IP를 [`PublicOnly`] 리졸버가 거른다. 연결은 거른 IP로만 하므로,
//!   검사한 뒤 DNS 답이 바뀌어도(DNS 리바인딩) 안쪽으로 가지 않는다.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use url::{Host, Url};

/// 요청해도 되는 주소의 규칙.
#[derive(Debug, Clone, Default)]
pub struct Addresses {
    /// 공개되지 않은 IP인데도 요청해도 되는 주소(테스트의 로컬 가짜 페이지). 주소에 IP를 그대로 쓴 경우에만 본다.
    allowed_private: Vec<SocketAddr>,
}

impl Addresses {
    pub fn new(allowed_private: Vec<SocketAddr>) -> Self {
        Self { allowed_private }
    }

    /// 이 주소로 요청해도 되는가: http·https이고, 호스트가 이름이거나 공개된 IP(또는 허락한 주소)이다.
    /// 이름은 여기서 통과하고, DNS로 푼 IP는 [`PublicOnly`]가 본다.
    pub fn may_request(&self, url: &Url) -> bool {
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
            || url
                .port_or_known_default()
                .is_some_and(|port| self.allowed_private.contains(&SocketAddr::new(ip, port)))
    }
}

/// DNS로 푼 IP 가운데 공개된 IP만 남기는 리졸버. 남는 것이 없으면 실패한다(요청하지 않는다).
/// 허락한 주소([`Addresses`])는 보지 않는다: 이름이 공개되지 않은 IP로 풀리면 언제나 막는다.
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

/// 인터넷에 공개된 IP인가. 루프백, 사설망, 링크 로컬, 공유 주소(CGNAT), 문서용, 멀티캐스트, 예약된 대역은 아니다.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || a == 0 // 0.0.0.0/8 "이 망"
        || ip.is_loopback() // 127.0.0.0/8
        || ip.is_private() // 10/8, 172.16/12, 192.168/16
        || ip.is_link_local() // 169.254/16 (클라우드 메타데이터)
        || (a == 100 && (64..128).contains(&b)) // 100.64/10 공유 주소(CGNAT)
        || (a == 192 && b == 0 && c == 0) // 192.0.0/24 IETF 프로토콜용
        || ip.is_documentation() // 192.0.2/24, 198.51.100/24, 203.0.113/24
        || (a == 198 && (b == 18 || b == 19)) // 198.18/15 성능 시험용
        || ip.is_multicast() // 224/4
        || a >= 240) // 240/4 예약, 255.255.255.255 브로드캐스트
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    // IPv4를 담은 IPv6(::ffff:a.b.c.d)는 그 IPv4로 본다.
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_public_v4(v4);
    }
    let segments = ip.segments();
    // 공개된 유니캐스트는 2000::/3뿐이다. ::1, ::, fc00::/7, fe80::/10, ff00::/8, 64:ff9b::/96 등은 여기서 빠진다.
    if segments[0] & 0xe000 != 0x2000 {
        return false;
    }
    match segments[0] {
        // 2001::/23 IETF 프로토콜용(Teredo 포함), 2001:db8::/32 문서용
        0x2001 => !(segments[1] < 0x0200 || segments[1] == 0x0db8),
        // 2002::/16 6to4: 안에 담은 IPv4로 본다.
        0x2002 => {
            let [a, b] = segments[1].to_be_bytes();
            let [c, d] = segments[2].to_be_bytes();
            is_public_v4(Ipv4Addr::new(a, b, c, d))
        }
        _ => true,
    }
}

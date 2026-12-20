use qrcheck::link::{self, Hop};
use std::{
    io::Read,
    net::{IpAddr, ToSocketAddrs},
    time::Duration,
};
use url::Url;

fn public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v) => {
            let [a, b, _, _] = v.octets();
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_documentation()
                || a == 0
                || a >= 224
                || a == 100 && (64..128).contains(&b)
                || a == 198 && (18..20).contains(&b)
                || a == 192 && b == 0)
        }
        IpAddr::V6(v) => {
            (0x2001..0x4000).contains(&v.segments()[0])
                && !matches!(v.segments()[0], 0x2001 | 0x2002)
        }
    }
}

pub fn check(raw: &str) -> String {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(8))
        .try_proxy_from_env(false)
        .resolver(|addr: &str| Ok(addr.to_socket_addrs()?.filter(|a| public(a.ip())).collect()))
        .user_agent("qrcheck/0.1 (+https://www.vividqr.app/)")
        .build();
    let Ok(mut url) = Url::parse(raw) else {
        return "invalid URL".into();
    };
    let mut hops = Vec::new();
    for _ in 0..8 {
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
        {
            return "blocked URL".into();
        }
        let response = match agent.get(url.as_str()).call() {
            Ok(r) | Err(ureq::Error::Status(_, r)) => r,
            Err(_) => return "unreachable or blocked".into(),
        };
        let status = response.status();
        let mut hop = Hop {
            url: url.to_string(),
            status,
            location: None,
            error: None,
            title: None,
            text: None,
        };
        if (300..400).contains(&status) {
            let Some(next) = response.header("Location").and_then(|v| url.join(v).ok()) else {
                return "invalid redirect".into();
            };
            hop.location = Some(next.to_string());
            hops.push(hop);
            url = next;
            continue;
        }
        if response.content_type() == "text/html" {
            let mut bytes = Vec::new();
            if response
                .into_reader()
                .take(65536)
                .read_to_end(&mut bytes)
                .is_ok()
            {
                hop.text = Some(String::from_utf8_lossy(&bytes).into_owned());
            }
        }
        hops.push(hop);
        let reason = link::judge(&hops).unwrap().reason;
        return format!(
            "{} ({status})",
            serde_json::json!(reason)
                .as_str()
                .unwrap()
                .replace('_', " ")
        );
    }
    "too many redirects".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_addresses_excluded() {
        for addr in [
            "127.0.0.1",
            "169.254.169.254",
            "::1",
            "::ffff:10.0.0.1",
            "fc00::1",
            "192.168.1.1",
        ] {
            assert!(!public(addr.parse().unwrap()));
        }
        assert!(public("1.1.1.1".parse().unwrap()));
        assert_eq!(check("https://example.com:8888"), "blocked URL");
    }
}

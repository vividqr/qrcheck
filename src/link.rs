//! What a scan of the code does: the kind of content, and where its link ends up.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadKind {
    Link,
    Wifi,
    Email,
    Phone,
    Sms,
    Contact,
    Text,
}

#[derive(Debug, Clone, Serialize)]
pub struct Payload {
    pub kind: PayloadKind,
    /// The http(s) link inside the code, when there is one.
    pub url: Option<String>,
    pub host: Option<String>,
}

/// The host of an http(s) URL, lower case, without port or credentials. None for anything else.
pub fn host_of(url: &str) -> Option<String> {
    let lower = url.trim().to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = if host.starts_with('[') {
        host.split(']').next()?.trim_start_matches('[')
    } else {
        host.split(':').next()?
    };
    (!host.is_empty()).then(|| host.trim_end_matches('.').to_string())
}

pub fn classify(content: &str) -> Payload {
    let t = content.trim();
    let upper = t.to_ascii_uppercase();
    let kind = if host_of(t).is_some() {
        PayloadKind::Link
    } else if upper.starts_with("WIFI:") {
        PayloadKind::Wifi
    } else if upper.starts_with("MAILTO:") || upper.starts_with("MATMSG:") {
        PayloadKind::Email
    } else if upper.starts_with("TEL:") {
        PayloadKind::Phone
    } else if upper.starts_with("SMSTO:") || upper.starts_with("SMS:") {
        PayloadKind::Sms
    } else if upper.starts_with("BEGIN:VCARD") || upper.starts_with("MECARD:") {
        PayloadKind::Contact
    } else {
        PayloadKind::Text
    };
    let url = (kind == PayloadKind::Link).then(|| t.to_string());
    Payload {
        kind,
        host: url.as_deref().and_then(host_of),
        url,
    }
}

/// Second-level labels under which registrations sit one level deeper (example.co.uk).
const SECOND_LEVEL: &[&str] = &[
    "co", "com", "org", "net", "gov", "edu", "ac", "or", "ne", "go",
];

/// The part of a host its owner registered: menu.cafe.example.co.uk -> example.co.uk. An approximation without the full suffix list.
pub fn site_of(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() <= 2 || labels.iter().all(|l| l.chars().all(|c| c.is_ascii_digit())) {
        return labels.join(".");
    }
    let n = labels.len();
    let keep = if labels[n - 1].len() == 2 && SECOND_LEVEL.contains(&labels[n - 2]) {
        3
    } else {
        2
    };
    labels[n - keep..].join(".")
}

/// One request the server made while following the link.
#[derive(Debug, Clone, Deserialize)]
pub struct Hop {
    pub url: String,
    /// HTTP status; 0 when the request failed.
    #[serde(default)]
    pub status: u16,
    /// Where it forwards next, if anywhere.
    #[serde(default)]
    pub location: Option<String>,
    /// dns, connect, tls, timeout, blocked or too_many_redirects.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    /// The start of the page's visible text.
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The final page answers normally.
    Working,
    /// The forwarding service shows an inactive, expired or upgrade page.
    ForwardingStopped,
    /// The page at the end is gone (404, 410).
    PageGone,
    /// The site at the end answers with a server error.
    ServerError,
    /// The site could not be reached at all.
    Unreachable,
    /// The site refused an automated check, so the result is unknown.
    CheckBlocked,
    TooManyRedirects,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CodeKind {
    /// The link opens the destination directly; no service in between.
    Static,
    /// The link passes through another site that forwards it.
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    CodeLink,
    Forwarding,
    Destination,
}

#[derive(Debug, Clone, Serialize)]
pub struct HopView {
    pub url: String,
    pub host: Option<String>,
    pub status: u16,
    pub error: Option<String>,
    pub role: Role,
}

#[derive(Debug, Clone, Serialize)]
pub struct LinkReport {
    pub reason: Reason,
    pub code_kind: CodeKind,
    /// The site that forwards the scan, for a dynamic code.
    pub forwarder: Option<String>,
    pub final_url: String,
    pub final_status: u16,
    /// The words on the final page that show the code was switched off.
    pub evidence: Option<String>,
    pub hops: Vec<HopView>,
}

/// Phrases that, on the page a scan ends on, show the forwarding was switched off.
const STOPPED: &[&str] = &[
    "qr code is inactive",
    "qr code is not active",
    "qr code is no longer active",
    "qr code has been deactivated",
    "qr code is deactivated",
    "qr code has expired",
    "qr code expired",
    "qr code has been disabled",
    "qr code is disabled",
    "qr code has been paused",
    "qr code is paused",
    "qr code has been suspended",
    "code is inactive",
    "code has expired",
    "code has been deactivated",
    "code is no longer active",
    "reactivate your qr",
    "reactivate this qr",
    "upgrade to reactivate",
    "trial has ended",
    "trial has expired",
    "free trial expired",
    "subscription has expired",
    "subscription has ended",
    "link has expired",
    "link is inactive",
    "link has been disabled",
];

fn stopped_phrase(hop: &Hop) -> Option<String> {
    let text = format!(
        "{} {}",
        hop.title.as_deref().unwrap_or(""),
        hop.text.as_deref().unwrap_or("")
    )
    .to_lowercase()
    .replace(['’', '\''], "'");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    STOPPED
        .iter()
        .find(|p| text.contains(*p))
        .map(|p| p.to_string())
}

/// Judges the redirect chain the server recorded, first request first.
pub fn judge(hops: &[Hop]) -> Option<LinkReport> {
    let first = hops.first()?;
    let last = hops.last()?;
    let first_site = host_of(&first.url).map(|h| site_of(&h));
    let last_site = host_of(&last.url).map(|h| site_of(&h));
    let left_first_site = hops
        .iter()
        .any(|h| host_of(&h.url).map(|x| site_of(&x)) != first_site);
    let code_kind = if left_first_site {
        CodeKind::Dynamic
    } else {
        CodeKind::Static
    };

    let evidence = stopped_phrase(last);
    // A switched-off code usually lands on the forwarder's own page. A page elsewhere only counts when it says "QR".
    let stopped = evidence
        .as_deref()
        .is_some_and(|p| last_site == first_site || p.contains("qr"));
    let reason = match (&last.error, last.status) {
        (Some(e), _) if e == "too_many_redirects" => Reason::TooManyRedirects,
        (Some(e), _) if e == "blocked" => Reason::CheckBlocked,
        (Some(_), _) | (None, 0) => Reason::Unreachable,
        _ if stopped => Reason::ForwardingStopped,
        (None, 404 | 410) => Reason::PageGone,
        (None, 401 | 403 | 429) => Reason::CheckBlocked,
        (None, s) if s >= 500 => Reason::ServerError,
        (None, s) if (200..400).contains(&s) => Reason::Working,
        _ => Reason::PageGone,
    };
    // A dead code's own page belongs to the forwarder, even though the scan never left its site.
    let code_kind = if reason == Reason::ForwardingStopped {
        CodeKind::Dynamic
    } else {
        code_kind
    };

    let n = hops.len();
    let views = hops
        .iter()
        .enumerate()
        .map(|(i, h)| HopView {
            url: h.url.clone(),
            host: host_of(&h.url),
            status: h.status,
            error: h.error.clone(),
            role: if i == 0 {
                Role::CodeLink
            } else if i + 1 == n
                && !(reason == Reason::ForwardingStopped && last_site == first_site)
            {
                Role::Destination
            } else {
                Role::Forwarding
            },
        })
        .collect();
    Some(LinkReport {
        reason,
        code_kind,
        forwarder: (code_kind == CodeKind::Dynamic)
            .then(|| host_of(&first.url))
            .flatten(),
        final_url: last.url.clone(),
        final_status: last.status,
        evidence: if stopped { evidence } else { None },
        hops: views,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hop(url: &str, status: u16) -> Hop {
        Hop {
            url: url.into(),
            status,
            location: None,
            error: None,
            title: None,
            text: None,
        }
    }
    fn page(url: &str, status: u16, title: &str, text: &str) -> Hop {
        Hop {
            title: Some(title.into()),
            text: Some(text.into()),
            ..hop(url, status)
        }
    }

    #[test]
    fn classifies_payloads() {
        assert_eq!(classify("https://Example.com/menu").kind, PayloadKind::Link);
        assert_eq!(
            classify("https://Example.com:8443/menu").host.as_deref(),
            Some("example.com")
        );
        assert_eq!(classify("WIFI:T:WPA;S:x;P:y;;").kind, PayloadKind::Wifi);
        assert_eq!(classify("mailto:a@b.example").kind, PayloadKind::Email);
        assert_eq!(classify("tel:+48123").kind, PayloadKind::Phone);
        assert_eq!(
            classify("BEGIN:VCARD\nEND:VCARD").kind,
            PayloadKind::Contact
        );
        assert_eq!(classify("www.cafe.example").kind, PayloadKind::Text);
        assert_eq!(classify("ftp://cafe.example").kind, PayloadKind::Text);
    }

    #[test]
    fn finds_the_registered_site() {
        assert_eq!(site_of("menu.cafe.example"), "cafe.example");
        assert_eq!(site_of("www.shop.example.co.uk"), "example.co.uk");
        assert_eq!(site_of("a.b.example.com.pl"), "example.com.pl");
        assert_eq!(site_of("203.0.113.9"), "203.0.113.9");
    }

    #[test]
    fn a_link_to_your_own_site_is_static_and_working() {
        let r = judge(&[
            hop("http://cafe.example/menu", 301),
            page(
                "https://www.cafe.example/menu",
                200,
                "Menu",
                "Soup of the day",
            ),
        ])
        .unwrap();
        assert_eq!(r.reason, Reason::Working);
        assert_eq!(r.code_kind, CodeKind::Static);
        assert_eq!(r.forwarder, None);
        assert_eq!(r.hops[1].role, Role::Destination);
    }

    #[test]
    fn a_forwarded_link_is_dynamic() {
        let r = judge(&[
            hop("https://qr-service.example/x7", 302),
            page("https://cafe.example/menu", 200, "Menu", ""),
        ])
        .unwrap();
        assert_eq!(r.reason, Reason::Working);
        assert_eq!(r.code_kind, CodeKind::Dynamic);
        assert_eq!(r.forwarder.as_deref(), Some("qr-service.example"));
        assert_eq!(r.hops[0].role, Role::CodeLink);
    }

    #[test]
    fn spots_a_switched_off_code_on_the_forwarders_page() {
        let r = judge(&[
            hop("https://qr-service.example/x7", 302),
            page(
                "https://qr-service.example/inactive?id=x7",
                200,
                "Code inactive",
                "This QR Code is   inactive. Upgrade your plan to reactivate it.",
            ),
        ])
        .unwrap();
        assert_eq!(r.reason, Reason::ForwardingStopped);
        assert_eq!(r.code_kind, CodeKind::Dynamic);
        assert_eq!(r.evidence.as_deref(), Some("qr code is inactive"));
        assert_eq!(r.hops[1].role, Role::Forwarding);
    }

    #[test]
    fn a_switched_off_page_with_no_redirect_still_counts() {
        let r = judge(&[page(
            "https://qr-service.example/x7",
            200,
            "Expired",
            "Your free trial has ended. Sign in to continue.",
        )])
        .unwrap();
        assert_eq!(r.reason, Reason::ForwardingStopped);
        assert_eq!(r.code_kind, CodeKind::Dynamic);
    }

    #[test]
    fn does_not_blame_forwarding_for_words_on_another_sites_page() {
        // A gym's own page about memberships, reached through a forwarder, is not a dead code.
        let r = judge(&[
            hop("https://qr-service.example/x7", 302),
            page(
                "https://gym.example/join",
                200,
                "Join",
                "Your subscription has expired? Renew at the desk.",
            ),
        ])
        .unwrap();
        assert_eq!(r.reason, Reason::Working);
        assert_eq!(r.evidence, None);
    }

    #[test]
    fn reports_missing_pages_errors_and_blocks() {
        assert_eq!(
            judge(&[hop("https://cafe.example/old", 404)])
                .unwrap()
                .reason,
            Reason::PageGone
        );
        assert_eq!(
            judge(&[hop("https://cafe.example/", 503)]).unwrap().reason,
            Reason::ServerError
        );
        assert_eq!(
            judge(&[hop("https://cafe.example/", 403)]).unwrap().reason,
            Reason::CheckBlocked
        );
        let dns = Hop {
            error: Some("dns".into()),
            ..hop("https://gone.example/", 0)
        };
        assert_eq!(judge(&[dns]).unwrap().reason, Reason::Unreachable);
        let looped = Hop {
            error: Some("too_many_redirects".into()),
            ..hop("https://a.example/", 0)
        };
        assert_eq!(judge(&[looped]).unwrap().reason, Reason::TooManyRedirects);
        assert!(judge(&[]).is_none());
    }
}

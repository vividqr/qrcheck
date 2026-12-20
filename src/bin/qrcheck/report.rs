use serde::Serialize;

#[derive(Default, Serialize)]
pub struct Report {
    pub files: Vec<FileReport>,
    pub links_checked: bool,
}
#[derive(Default, Serialize)]
pub struct FileReport {
    pub path: String,
    pub scanned: usize,
    pub unit: &'static str,
    pub interval_seconds: Option<f64>,
    pub codes: Vec<Code>,
    pub error: Option<String>,
    pub note: Option<&'static str>,
}
#[derive(Serialize)]
pub struct Code {
    pub index: usize,
    pub seconds: Option<f64>,
    pub last_seen_seconds: Option<f64>,
    pub bounds: [(i32, i32); 4],
    pub kind: String,
    pub url: Option<String>,
    pub contrast: f32,
    pub quiet_zone_modules: Option<f32>,
    pub issues: Vec<String>,
    pub link: Option<String>,
    pub duplicate: bool,
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            c if c.is_control() && c != '\n' => o.push('\u{FFFD}'),
            c => o.push(c),
        }
    }
    o
}

fn secs(c: &Code) -> Option<String> {
    let a = c.seconds?;
    Some(match c.last_seen_seconds {
        Some(b) if (b - a).abs() > 0.005 => format!("{a:.2}s to {b:.2}s"),
        _ => format!("{a:.2}s"),
    })
}

const CSS: &str = concat!(
    "*{box-sizing:border-box}body{margin:0;background:#f4f5fa;color:#1c1d2b;font:15px/1.5 system-ui,-apple-system,Segoe UI,sans-serif}",
    "main{max-width:980px;margin:0 auto;padding:24px 16px 40px}header{display:flex;flex-wrap:wrap;justify-content:space-between;align-items:baseline;gap:8px;margin-bottom:20px}",
    "h1{margin:0;font-size:1.9rem;letter-spacing:-.02em;background:linear-gradient(90deg,#5b3df5,#a23df5);-webkit-background-clip:text;background-clip:text;color:transparent}",
    ".credit{font-size:.8rem;color:#6b6d85}.credit a{color:inherit}",
    ".metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-bottom:24px}",
    ".m{background:#fff;border-radius:12px;padding:14px;box-shadow:0 1px 3px #0001}.m b{display:block;font-size:1.7rem}.m span{color:#6b6d85;font-size:.8rem;text-transform:uppercase;letter-spacing:.05em}",
    "section.f{background:#fff;border-radius:14px;padding:18px;margin-bottom:20px;box-shadow:0 1px 3px #0001}",
    "h2{margin:0 0 4px;font-size:1.05rem;word-break:break-all}.sub{color:#6b6d85;font-size:.85rem;margin:0 0 12px}",
    ".state{padding:12px;border-radius:8px;background:#eef0f7}.state.err{background:#fde8e8;color:#8a1c1c}",
    ".code{border:1px solid #e3e5f0;border-radius:10px;padding:12px;margin-top:10px;break-inside:avoid}",
    ".code h3{margin:0 0 6px;font-size:.95rem;display:flex;flex-wrap:wrap;gap:6px;align-items:center}",
    ".payload{font-family:ui-monospace,Menlo,monospace;font-size:.85rem;background:#f4f5fa;padding:8px;border-radius:6px;word-break:break-all;white-space:pre-wrap;margin:6px 0}",
    "dl{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:6px 14px;margin:8px 0 0}dt{font-size:.72rem;text-transform:uppercase;color:#6b6d85}dd{margin:0}",
    ".tag{font-size:.72rem;padding:2px 8px;border-radius:99px;background:#e8e4ff;color:#3b22b5}.tag.warn{background:#fff1d6;color:#8a5a00}.tag.ok{background:#dcf5e4;color:#14672f}",
    "ul{margin:4px 0 0;padding-left:20px}",
    "@media print{body{background:#fff}main{padding:0}.m,section.f{box-shadow:none;border:1px solid #ddd}h1{color:#5b3df5;background:none}}"
);

/// Renders a standalone, self-contained HTML report. All untrusted text is escaped.
pub fn html(report: &Report) -> String {
    let codes: usize = report.files.iter().map(|f| f.codes.len()).sum();
    let issues: usize = report
        .files
        .iter()
        .flat_map(|f| &f.codes)
        .map(|c| c.issues.len())
        .sum();
    let dups = report
        .files
        .iter()
        .flat_map(|f| &f.codes)
        .filter(|c| c.duplicate)
        .count();
    let errs = report.files.iter().filter(|f| f.error.is_some()).count();
    let scanned: usize = report.files.iter().map(|f| f.scanned).sum();

    let mut h = String::new();
    h.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>qrcheck report</title><style>");
    h.push_str(CSS);
    h.push_str("</style></head><body><main><header><h1>qrcheck</h1><span class=\"credit\">Preflight by <a href=\"https://www.vividqr.app/\" rel=\"noopener noreferrer\">VividQR</a></span></header>");
    h.push_str("<div class=\"metrics\">");
    for (n, l) in [
        (report.files.len(), "Files"),
        (scanned, "Scanned"),
        (codes, "Codes"),
        (issues, "Issues"),
        (dups, "Duplicates"),
        (errs, "File errors"),
    ] {
        h.push_str(&format!(
            "<div class=\"m\"><b>{n}</b><span>{l}</span></div>"
        ));
    }
    h.push_str("</div>");
    if !report.links_checked {
        h.push_str("<p>Offline scan. Destinations were not visited.</p>");
    }
    if report.files.iter().any(|f| f.interval_seconds.is_some()) {
        h.push_str("<p>Video times are approximate. Codes can appear between samples.</p>");
    }
    if report.files.is_empty() {
        h.push_str("<div class=\"state\">No files were provided.</div>");
    }
    for f in &report.files {
        let unit = match f.unit {
            "page" | "frame" | "image" => f.unit,
            _ => "item",
        };
        h.push_str(&format!(
            "<section class=\"f\"><h2>{}</h2><p class=\"sub\">{} {}{}{}</p>",
            esc(&f.path),
            f.scanned,
            unit,
            if f.scanned == 1 { "" } else { "s" },
            f.interval_seconds
                .map_or(String::new(), |i| format!(" · every {i}s"))
        ));
        if let Some(e) = &f.error {
            h.push_str(&format!(
                "<div class=\"state err\"><b>Error:</b> {}</div>",
                esc(e)
            ));
        } else if f.codes.is_empty() {
            h.push_str("<div class=\"state\">No QR code decoded.</div>");
        }
        if let Some(note) = f.note {
            h.push_str(&format!("<p>{}</p>", esc(note)));
        }
        for c in &f.codes {
            h.push_str(&format!(
                "<div class=\"code\"><h3>{} {} <span class=\"tag\">{}</span>",
                unit,
                c.index,
                esc(&c.kind)
            ));
            if c.duplicate {
                h.push_str("<span class=\"tag warn\">duplicate</span>");
            }
            h.push_str("</h3>");
            match &c.url {
                Some(u) => h.push_str(&format!("<div class=\"payload\">{}</div>", esc(u))),
                None => h.push_str("<div class=\"payload\">(no URL payload)</div>"),
            }
            h.push_str("<dl>");
            if let Some(t) = secs(c) {
                h.push_str(&format!("<div><dt>Time</dt><dd>{t}</dd></div>"));
            }
            h.push_str(&format!(
                "<div><dt>Contrast</dt><dd>{:.0}%</dd></div>",
                c.contrast * 100.0
            ));
            h.push_str(&format!(
                "<div><dt>Margin</dt><dd>{}</dd></div>",
                c.quiet_zone_modules
                    .map_or("unknown".to_string(), |m| format!("{m:.1} modules"))
            ));
            if report.links_checked {
                h.push_str(&format!(
                    "<div><dt>Link status</dt><dd>{}</dd></div>",
                    c.link.as_deref().map_or("not checked".to_string(), esc)
                ));
            }
            h.push_str("</dl>");
            if c.issues.is_empty() {
                h.push_str("<p><span class=\"tag ok\">No quality warnings</span></p>");
            } else {
                h.push_str("<ul>");
                for i in &c.issues {
                    h.push_str(&format!("<li>{}</li>", esc(i)));
                }
                h.push_str("</ul>");
            }
            h.push_str("</div>");
        }
        h.push_str("</section>");
    }
    h.push_str("</main></body></html>");
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_untrusted_text() {
        let x = "<script>alert(1)</script>\"'&";
        let r = Report {
            links_checked: true,
            files: vec![FileReport {
                path: x.into(),
                unit: "page",
                scanned: 1,
                error: Some(x.into()),
                codes: vec![Code {
                    index: 1,
                    seconds: None,
                    last_seen_seconds: None,
                    bounds: [(0, 0); 4],
                    kind: x.into(),
                    url: Some(format!("javascript:{x}")),
                    contrast: 0.5,
                    quiet_zone_modules: Some(4.0),
                    issues: vec![x.into()],
                    link: Some(x.into()),
                    duplicate: false,
                }],
                ..Default::default()
            }],
        };
        let h = html(&r);
        assert!(!h.contains("<script>"));
        assert!(h.contains("&lt;script&gt;"));
        assert_eq!(h.matches("<a ").count(), 1);
    }
}

#[path = "qrcheck/check.rs"]
mod check;
#[path = "qrcheck/media.rs"]
mod media;
#[path = "qrcheck/outputs.rs"]
mod outputs;
#[path = "qrcheck/report.rs"]
mod report;
use clap::Parser;
use qrcheck::{
    image::{analyze_all, Level, Luma},
    link,
};
use report::{Code, FileReport, Report};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    version,
    about = "Preflight QR codes in images, PDFs and videos locally. By VividQR."
)]
struct Args {
    /// Files or directories (recursive)
    #[arg(required = true)]
    inputs: Vec<PathBuf>,
    /// Seconds between video samples. Brief appearances can be missed.
    #[arg(long, default_value_t = 1.0, allow_negative_numbers = true)]
    interval: f64,
    /// Visit decoded HTTP(S) URLs, including redirects. Only use with trusted inputs.
    #[arg(long)]
    check_links: bool,
    /// Save a standalone HTML or JSON report (repeatable, new files only)
    #[arg(long = "report", value_name = "PATH")]
    reports: Vec<PathBuf>,
    /// Emit JSON to stdout instead of the terminal summary
    #[arg(long)]
    json: bool,
}

fn ext(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}
fn unit(path: &Path) -> Option<&'static str> {
    match ext(path).as_str() {
        "png" | "jpg" | "jpeg" | "webp" => Some("image"),
        "pdf" => Some("page"),
        "mp4" | "m4v" | "mov" | "mkv" | "avi" | "webm" => Some("frame"),
        _ => None,
    }
}

fn read_image(path: &Path) -> Result<image::GrayImage, String> {
    let mut reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(24000);
    limits.max_image_height = Some(24000);
    limits.max_alloc = Some(256_000_000);
    reader.limits(limits);
    let img = reader.decode().map_err(|e| e.to_string())?;
    if !img.color().has_alpha() {
        return Ok(img.into_luma8());
    }
    let la = img.into_luma_alpha8();
    Ok(image::GrayImage::from_fn(
        la.width(),
        la.height(),
        |x, y| {
            let [v, a] = la.get_pixel(x, y).0;
            image::Luma([255 - ((255 - v as u16) * a as u16 / 255) as u8])
        },
    ))
}

#[derive(Default)]
struct Batch {
    urls: HashSet<String>,
    checked: HashMap<String, String>,
}

impl Batch {
    fn scan(&mut self, path: &Path, args: &Args) -> FileReport {
        let unit = unit(path).unwrap_or("file");
        let video = unit == "frame";
        let mut file = FileReport {
            path: path.display().to_string(),
            unit,
            interval_seconds: video.then_some(args.interval),
            ..Default::default()
        };
        let mut previous: HashMap<String, Vec<usize>> = HashMap::new();
        let mut visit = |index: usize, img: image::GrayImage| {
            file.scanned += 1;
            let seconds = video.then_some((index - 1) as f64 * args.interval);
            let mut current: HashMap<String, Vec<usize>> = HashMap::new();
            let pixels = Luma {
                width: img.width() as usize,
                height: img.height() as usize,
                pixels: img.as_raw(),
            };
            let found_codes = analyze_all(&pixels);
            if unit == "image"
                && found_codes.is_empty()
                && qrcheck::image::whole_photo(&pixels).contrast_level != Level::Good
            {
                file.note =
                    Some("Low overall contrast. Try an original export or a sharper photo.");
            }
            for found in found_codes {
                let r = found.report;
                let content = r.content.unwrap_or_default();
                let q = r.quality;
                let mut issues = Vec::new();
                if r.inverted {
                    issues.push("Light on dark".to_owned())
                }
                if q.contrast_level != Level::Good {
                    issues.push("Low contrast".into())
                }
                match q.quiet_zone_modules {
                    // Allow a quarter module for rounding and detector corner error.
                    Some(m) if m < 3.75 => issues.push("Margin below 4 modules".into()),
                    None => issues.push("Margin unknown".into()),
                    _ => (),
                }
                if let Some(i) = previous.get_mut(&content).and_then(Vec::pop) {
                    let code = &mut file.codes[i];
                    code.last_seen_seconds = seconds;
                    code.contrast = code.contrast.min(q.contrast);
                    code.quiet_zone_modules = code
                        .quiet_zone_modules
                        .zip(q.quiet_zone_modules)
                        .map(|(a, b)| a.min(b));
                    for issue in issues {
                        if !code.issues.contains(&issue) {
                            code.issues.push(issue)
                        }
                    }
                    current.entry(content).or_default().push(i);
                    continue;
                }
                let payload = link::classify(&content);
                let duplicate = payload
                    .url
                    .as_ref()
                    .is_some_and(|url| !self.urls.insert(url.clone()));
                let link = payload
                    .url
                    .as_ref()
                    .filter(|_| args.check_links)
                    .map(|url| {
                        let result = self
                            .checked
                            .entry(url.clone())
                            .or_insert_with(|| check::check(url));
                        if !result.starts_with("working ") {
                            issues.push(format!("Link: {result}"))
                        }
                        result.clone()
                    });
                if video {
                    current.entry(content).or_default().push(file.codes.len());
                }
                file.codes.push(Code {
                    index,
                    seconds,
                    last_seen_seconds: seconds,
                    bounds: found.bounds,
                    kind: serde_json::json!(payload.kind)
                        .as_str()
                        .unwrap()
                        .to_string(),
                    url: payload.url,
                    contrast: q.contrast,
                    quiet_zone_modules: q.quiet_zone_modules,
                    issues,
                    link,
                    duplicate,
                });
            }
            previous = current;
        };
        let result = match unit {
            "image" => read_image(path).map(|img| visit(1, img)),
            "page" | "frame" => fs::canonicalize(path)
                .map_err(|e| e.to_string())
                .and_then(|p| media::scan(&p, video, args.interval, visit)),
            _ => Err("Unsupported file type".to_owned()),
        };
        file.error = result.err();
        if video && file.error.is_none() && file.codes.is_empty() && args.interval > 0.01 {
            file.note = Some(if args.interval > 0.1 {
                "Brief appearances can be missed. Try --interval 0.1 to sample more often."
            } else {
                "Brief appearances can be missed. Try --interval 0.01 to sample more often."
            });
        }
        file
    }
}

fn display(report: &Report) {
    let mut total = 0;
    let mut warnings = 0;
    let mut duplicates = 0;
    for file in &report.files {
        if let Some(e) = file.error.as_ref().filter(|_| file.scanned == 0) {
            println!("{}  Error: {e}", file.path.escape_debug());
            continue;
        }
        println!(
            "{}  ({} {}{})",
            file.path.escape_debug(),
            file.scanned,
            file.unit,
            if file.scanned == 1 { "" } else { "s" }
        );
        if let Some(e) = &file.error {
            println!("  Error: {e}");
        } else if file.codes.is_empty() {
            println!("  No QR code decoded. {}", file.note.unwrap_or(""));
        }
        for c in &file.codes {
            total += 1;
            warnings += usize::from(!c.issues.is_empty());
            duplicates += usize::from(c.duplicate);
            let time = c
                .seconds
                .map(|s| format!(" [{s:.2}s to {:.2}s]", c.last_seen_seconds.unwrap_or(s)))
                .unwrap_or_default();
            println!(
                "  {} {}{}  {}{}  {}",
                file.unit,
                c.index,
                time,
                c.url.as_ref().unwrap_or(&c.kind).escape_debug(),
                if c.duplicate { " (duplicate)" } else { "" },
                c.link.as_deref().unwrap_or_default()
            );
            for issue in &c.issues {
                println!("    ! {issue}")
            }
        }
    }
    if report
        .files
        .iter()
        .all(|file| file.scanned == 0 && file.error.is_some())
    {
        return;
    }
    println!(
        "{total} decoded · {warnings} with issues · {duplicates} repeated URL{} · {}",
        if duplicates == 1 { "" } else { "s" },
        if report.links_checked {
            "link checks enabled"
        } else {
            "offline"
        }
    );
}

/// True the first time a (canonicalized) input path is seen.
fn first_input(seen: &mut HashSet<PathBuf>, path: &Path) -> bool {
    seen.insert(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()))
}

fn run(args: Args) -> Result<u8, String> {
    if !(0.01..=3600.).contains(&args.interval) {
        return Err("Use an interval between 0.01 and 3600 seconds".into());
    }
    let outputs = outputs::prepare(&args.reports)?;
    let mut seen = HashSet::new();
    let mut report = Report {
        links_checked: args.check_links,
        ..Default::default()
    };
    let mut batch = Batch::default();
    for input in &args.inputs {
        if input.is_dir() {
            let mut found = false;
            for entry in walkdir::WalkDir::new(input).sort_by_file_name() {
                match entry {
                    Ok(e) if e.file_type().is_file() && unit(e.path()).is_some() => {
                        found = true;
                        if first_input(&mut seen, e.path()) {
                            report.files.push(batch.scan(e.path(), &args))
                        }
                    }
                    Err(e) => {
                        found = true;
                        report.files.push(FileReport {
                            path: input.display().to_string(),
                            error: Some(e.to_string()),
                            ..Default::default()
                        })
                    }
                    _ => (),
                }
            }
            if !found {
                report.files.push(FileReport {
                    path: input.display().to_string(),
                    error: Some("No supported files".into()),
                    ..Default::default()
                })
            }
        } else if first_input(&mut seen, input) {
            report.files.push(batch.scan(input, &args))
        }
    }
    outputs.write(&report)?;
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("serializable report")
        )
    } else {
        display(&report)
    }
    Ok(if report.files.iter().any(|f| f.error.is_some()) {
        2
    } else if report
        .files
        .iter()
        .any(|f| f.codes.is_empty() || f.codes.iter().any(|c| !c.issues.is_empty()))
    {
        1
    } else {
        0
    })
}
fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("qrcheck: {e}");
            ExitCode::from(2)
        }
    }
}

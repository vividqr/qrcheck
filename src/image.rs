//! Reads a QR code from a greyscale photo and judges how well it is printed.

use serde::Serialize;

/// A greyscale image, one byte of luminance per pixel (0 black, 255 white).
pub struct Luma<'a> {
    pub width: usize,
    pub height: usize,
    pub pixels: &'a [u8],
}

impl Luma<'_> {
    fn at(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.width + x]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Good,
    Warn,
    Bad,
    /// The photo does not show enough to judge.
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct Quality {
    /// Difference between dark and light parts, 0 to 1.
    pub contrast: f32,
    pub contrast_level: Level,
    /// Clear margin around the code, in modules (the code's small squares). None when the photo is cropped too tight.
    pub quiet_zone_modules: Option<f32>,
    pub quiet_zone_level: Level,
    /// Share of the photo's area the code covers, 0 to 1.
    pub frame_share: f32,
    pub frame_level: Level,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImageReport {
    pub decoded: bool,
    pub content: Option<String>,
    /// The code only read once the photo was inverted: light squares on a dark background.
    pub inverted: bool,
    /// The finder squares were found, even if the code could not be read.
    pub code_found: bool,
    pub version: Option<usize>,
    pub modules: Option<usize>,
    pub quality: Quality,
}

type Bounds = [(i32, i32); 4];

struct Found {
    content: Option<String>,
    version: Option<usize>,
    bounds: Bounds,
}

fn detect(img: &Luma, invert: bool) -> Vec<Found> {
    let mut prepared =
        rqrr::PreparedImage::prepare_from_greyscale(img.width, img.height, |x, y| {
            let v = img.at(x, y);
            if invert {
                255 - v
            } else {
                v
            }
        });
    prepared
        .detect_grids()
        .into_iter()
        .map(|grid| {
            let bounds = grid.bounds.map(|p| (p.x, p.y));
            match grid.decode() {
                Ok((meta, content)) => Found {
                    content: Some(content),
                    version: Some(meta.version.0),
                    bounds,
                },
                Err(_) => Found {
                    content: None,
                    version: None,
                    bounds,
                },
            }
        })
        .collect()
}

/// Halves the image, averaging each 2x2 block. Large, noisy photos often read better smaller.
fn half(img: &Luma) -> (usize, usize, Vec<u8>) {
    let (w, h) = (img.width / 2, img.height / 2);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let s = img.at(2 * x, 2 * y) as u32
                + img.at(2 * x + 1, 2 * y) as u32
                + img.at(2 * x, 2 * y + 1) as u32
                + img.at(2 * x + 1, 2 * y + 1) as u32;
            out.push((s / 4) as u8);
        }
    }
    (w, h, out)
}

fn percentile(hist: &[u32; 256], total: u32, p: f32) -> u8 {
    let target = (total as f32 * p).ceil().max(1.0) as u32;
    let mut seen = 0;
    for (v, n) in hist.iter().enumerate() {
        seen += n;
        if seen >= target {
            return v as u8;
        }
    }
    255
}

fn bbox(b: &Bounds, img: &Luma) -> (usize, usize, usize, usize) {
    let clamp = |v: i32, max: usize| v.clamp(0, max as i32 - 1) as usize;
    let xs = b.iter().map(|p| p.0);
    let ys = b.iter().map(|p| p.1);
    (
        clamp(xs.clone().min().unwrap_or(0), img.width),
        clamp(ys.clone().min().unwrap_or(0), img.height),
        clamp(xs.max().unwrap_or(0), img.width),
        clamp(ys.max().unwrap_or(0), img.height),
    )
}

fn dist(a: (i32, i32), b: (i32, i32)) -> f32 {
    (a.0 as f32 - b.0 as f32).hypot(a.1 as f32 - b.1 as f32)
}

fn contrast_level(c: f32) -> Level {
    if c >= 0.5 {
        Level::Good
    } else if c >= 0.3 {
        Level::Warn
    } else {
        Level::Bad
    }
}

/// Measures contrast inside the code and the clear margin around it.
fn measure(img: &Luma, bounds: &Bounds, modules: Option<usize>, inverted: bool) -> Quality {
    let (x0, y0, x1, y1) = bbox(bounds, img);
    let mut hist = [0u32; 256];
    let mut total = 0;
    for y in y0..=y1 {
        for x in x0..=x1 {
            hist[img.at(x, y) as usize] += 1;
            total += 1;
        }
    }
    let dark = percentile(&hist, total, 0.10) as f32;
    let light = percentile(&hist, total, 0.90) as f32;
    let contrast = ((light - dark) / 255.0).max(0.0);
    let threshold = (dark + light) / 2.0;

    let side = (dist(bounds[0], bounds[1])
        + dist(bounds[1], bounds[2])
        + dist(bounds[2], bounds[3])
        + dist(bounds[3], bounds[0]))
        / 4.0;
    // Without a decoded version, assume a small code (version 3, 29 modules), the most common for a short link.
    let module_px = (side / modules.unwrap_or(29) as f32).max(1.0);

    // Walk outwards from just inside each edge, one pixel line at a time. The code ends at its last line
    // with dark squares (the finder squares guarantee some); the margin runs until the next marked line.
    let is_mark = |v: u8| {
        if inverted {
            v as f32 > threshold
        } else {
            (v as f32) < threshold
        }
    };
    let (w, h) = (img.width as i64, img.height as i64);
    let (x0, y0, x1, y1) = (x0 as i64, y0 as i64, x1 as i64, y1 as i64);
    let start = (2.0 * module_px) as i64;
    let mut margins = Vec::with_capacity(4);
    for side in 0..4 {
        let mut cropped = false;
        // Line d of a side: its position and the span it covers along that side.
        let line = |d: i64| -> Option<(i64, i64, bool)> {
            let (pos, horizontal, limit) = match side {
                0 => (y0 - d, true, h),
                1 => (x1 + d, false, w),
                2 => (y1 + d, true, h),
                _ => (x0 - d, false, w),
            };
            (pos >= 0 && pos < limit).then_some((pos, if horizontal { 0 } else { 1 }, horizontal))
        };
        let marked = |pos: i64, horizontal: bool| -> bool {
            let (a, b) = if horizontal { (x0, x1) } else { (y0, y1) };
            let (mut marks, mut count) = (0u32, 0u32);
            for t in a..=b {
                let (x, y) = if horizontal { (t, pos) } else { (pos, t) };
                count += 1;
                if is_mark(img.at(x as usize, y as usize)) {
                    marks += 1;
                }
            }
            marks as f32 / count.max(1) as f32 > 0.03
        };
        let mut clear_from: Option<i64> = None;
        let margin;
        let mut d = -start;
        loop {
            let Some((pos, _, horizontal)) = line(d) else {
                cropped = true;
                margin = clear_from.map_or(0, |c| d - c);
                break;
            };
            match (marked(pos, horizontal), clear_from) {
                (true, Some(c)) => {
                    margin = d - c;
                    break;
                }
                (true, None) => {}
                (false, None) => clear_from = Some(d),
                (false, Some(_)) => {}
            }
            if d > start + (8.0 * module_px) as i64 {
                margin = d - clear_from.unwrap_or(d);
                break;
            }
            d += 1;
        }
        margins.push((margin as f32 / module_px, cropped));
    }
    // A side that runs off the photo only shows a lower bound for its margin.
    let (narrowest, cropped) = margins
        .iter()
        .cloned()
        .fold((f32::INFINITY, false), |a, m| if m.0 < a.0 { m } else { a });
    let quiet_zone_modules = if cropped && narrowest < 2.0 {
        None
    } else {
        Some((narrowest * 10.0).round() / 10.0)
    };
    let quiet_zone_level = match quiet_zone_modules {
        None => Level::Unknown,
        Some(q) if q >= 2.0 => Level::Good,
        Some(q) if q >= 1.0 => Level::Warn,
        Some(_) => Level::Bad,
    };
    let frame_share = ((x1 - x0) * (y1 - y0)) as f32 / (img.width * img.height) as f32;
    Quality {
        contrast,
        contrast_level: contrast_level(contrast),
        quiet_zone_modules,
        quiet_zone_level,
        frame_share,
        frame_level: if frame_share >= 0.04 {
            Level::Good
        } else {
            Level::Warn
        },
    }
}

/// Contrast of the whole photo, for when no code was found at all.
pub fn whole_photo(img: &Luma) -> Quality {
    let mut hist = [0u32; 256];
    for &v in img.pixels {
        hist[v as usize] += 1;
    }
    let total = img.pixels.len() as u32;
    let contrast = (percentile(&hist, total, 0.95) as f32 - percentile(&hist, total, 0.05) as f32)
        .max(0.0)
        / 255.0;
    Quality {
        contrast,
        contrast_level: contrast_level(contrast),
        quiet_zone_modules: None,
        quiet_zone_level: Level::Unknown,
        frame_share: 0.0,
        frame_level: Level::Unknown,
    }
}

fn scale(bounds: Bounds, by: i32) -> Bounds {
    bounds.map(|(x, y)| (x * by, y * by))
}

/// Reads the code in a photo: as is, inverted (light on dark), then at half size.
pub fn analyze(img: &Luma) -> ImageReport {
    assert_eq!(
        img.pixels.len(),
        img.width * img.height,
        "pixel buffer does not match the size"
    );
    let mut best: Option<(Found, bool)> = None;
    let small = (img.width >= 400 && img.height >= 400).then(|| half(img));
    'search: for invert in [false, true] {
        let mut attempts: Vec<(Vec<Found>, i32)> = vec![(detect(img, invert), 1)];
        if let Some((w, h, px)) = &small {
            attempts.push((
                detect(
                    &Luma {
                        width: *w,
                        height: *h,
                        pixels: px,
                    },
                    invert,
                ),
                2,
            ));
        }
        for (found, factor) in attempts {
            for f in found {
                let f = Found {
                    bounds: scale(f.bounds, factor),
                    ..f
                };
                let decoded = f.content.is_some();
                if decoded || best.is_none() {
                    best = Some((f, invert));
                }
                if decoded {
                    break 'search;
                }
            }
        }
    }
    match best {
        None => ImageReport {
            decoded: false,
            content: None,
            inverted: false,
            code_found: false,
            version: None,
            modules: None,
            quality: whole_photo(img),
        },
        Some((f, inverted)) => {
            let modules = f.version.map(|v| 17 + 4 * v);
            ImageReport {
                decoded: f.content.is_some(),
                inverted: inverted && f.content.is_some(),
                code_found: true,
                version: f.version,
                modules,
                quality: measure(img, &f.bounds, modules, inverted),
                content: f.content,
            }
        }
    }
}

/// A decoded code and its corners in original image coordinates.
#[derive(Debug, Clone, Serialize)]
pub struct Located {
    pub bounds: [(i32, i32); 4],
    pub report: ImageReport,
}

fn same_location(a: &Bounds, b: &Bounds) -> bool {
    let rect = |p: &Bounds| {
        (
            p.iter().map(|v| v.0 as f64).fold(f64::INFINITY, f64::min),
            p.iter().map(|v| v.1 as f64).fold(f64::INFINITY, f64::min),
            p.iter()
                .map(|v| v.0 as f64)
                .fold(f64::NEG_INFINITY, f64::max),
            p.iter()
                .map(|v| v.1 as f64)
                .fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let (ax, ay, ar, ab) = rect(a);
    let (bx, by, br, bb) = rect(b);
    let overlap = (ar.min(br) - ax.max(bx)).max(0.0) * (ab.min(bb) - ay.max(by)).max(0.0);
    let smaller = ((ar - ax) * (ab - ay)).min((br - bx) * (bb - by));
    smaller > 0.0 && overlap / smaller > 0.55
}

/// Read all successfully decoded codes, keeping separate instances of the same payload.
pub fn analyze_all(img: &Luma) -> Vec<Located> {
    assert_eq!(
        img.pixels.len(),
        img.width * img.height,
        "pixel buffer does not match the size"
    );
    if img.width == 0 || img.height == 0 {
        return Vec::new();
    }
    let small = (img.width >= 400 && img.height >= 400).then(|| half(img));
    let mut results: Vec<Located> = Vec::new();
    for invert in [false, true] {
        let mut attempts = vec![(detect(img, invert), 1)];
        if let Some((w, h, px)) = &small {
            attempts.push((
                detect(
                    &Luma {
                        width: *w,
                        height: *h,
                        pixels: px,
                    },
                    invert,
                ),
                2,
            ));
        }
        for (found, factor) in attempts {
            for f in found {
                if f.content.is_none() {
                    continue;
                }
                let bounds = scale(f.bounds, factor);
                if results.iter().any(|r| same_location(&r.bounds, &bounds)) {
                    continue;
                }
                let modules = f.version.map(|v| 17 + 4 * v);
                results.push(Located {
                    bounds,
                    report: ImageReport {
                        decoded: true,
                        content: f.content,
                        inverted: invert,
                        code_found: true,
                        version: f.version,
                        modules,
                        quality: measure(img, &bounds, modules, invert),
                    },
                });
            }
        }
    }
    results
}

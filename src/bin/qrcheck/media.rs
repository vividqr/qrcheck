use image::GrayImage;
use std::io::BufRead;
use std::path::Path;
use std::process::{Command, Stdio};

fn token<R: BufRead>(r: &mut R) -> Result<Option<Vec<u8>>, String> {
    let mut out = Vec::new();
    loop {
        let buf = r.fill_buf().map_err(|e| e.to_string())?;
        if buf.is_empty() {
            return if out.is_empty() {
                Ok(None)
            } else {
                Err("truncated PGM header".into())
            };
        }
        let b = buf[0];
        r.consume(1);
        if b.is_ascii_whitespace() {
            if !out.is_empty() {
                return Ok(Some(out));
            }
        } else if b == b'#' && out.is_empty() {
            let mut line = Vec::new();
            r.read_until(b'\n', &mut line).map_err(|e| e.to_string())?;
        } else {
            if out.len() >= 32 {
                return Err("invalid PGM header".into());
            }
            out.push(b);
        }
    }
}

fn frame<R: BufRead>(r: &mut R) -> Result<Option<GrayImage>, String> {
    match token(r)? {
        None => return Ok(None),
        Some(t) if t == b"P5" => (),
        _ => return Err("expected binary PGM".into()),
    }
    let mut number = || -> Result<u32, String> {
        let t = token(r)?.ok_or("truncated PGM header")?;
        std::str::from_utf8(&t)
            .map_err(|e| e.to_string())?
            .parse()
            .map_err(|_| "invalid PGM number".into())
    };
    let w = number()?;
    let h = number()?;
    let max = number()?;
    let size = (w as usize)
        .checked_mul(h as usize)
        .ok_or("PGM dimensions overflow")?;
    if max != 255 || w == 0 || h == 0 || size > 100_000_000 {
        return Err("unsupported PGM dimensions or depth".into());
    }
    let mut data = vec![0; size];
    r.read_exact(&mut data)
        .map_err(|e| format!("truncated PGM pixels: {e}"))?;
    GrayImage::from_raw(w, h, data)
        .map(Some)
        .ok_or("invalid PGM image".into())
}

pub fn scan(
    path: &Path,
    video: bool,
    interval: f64,
    mut visit: impl FnMut(usize, GrayImage),
) -> Result<(), String> {
    if video && (!interval.is_finite() || interval <= 0.0) {
        return Err("video interval must be positive and finite".into());
    }
    let mut cmd = if video {
        let mut c = Command::new("ffmpeg");
        c.args([
            "-v",
            "error",
            "-nostdin",
            "-protocol_whitelist",
            "file,pipe",
            "-i",
        ])
        .arg(path)
        .args([
            "-vf",
            &format!("setpts=PTS-STARTPTS,fps=1/{interval}:start_time=0:round=up:eof_action=pass"),
            "-f",
            "image2pipe",
            "-vcodec",
            "pgm",
            "-",
        ]);
        c
    } else {
        let mut c = Command::new("pdftoppm");
        c.args(["-r", "180", "-gray"]).arg(path);
        c
    };
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| {
            format!(
                "could not start {}: {e}",
                cmd.get_program().to_string_lossy()
            )
        })?;
    let stdout = child.stdout.take().ok_or("missing decoder stdout")?;
    let mut reader = std::io::BufReader::new(stdout);
    let result: Result<usize, String> = (|| {
        let mut count = 0;
        while let Some(img) = frame(&mut reader)? {
            count += 1;
            visit(count, img);
        }
        Ok(count)
    })();
    drop(reader);
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child
        .wait()
        .map_err(|e| format!("decoder wait failed: {e}"))?;
    let count = result?;
    if !status.success() {
        return Err(format!("media decoder failed: {status}"));
    }
    if count == 0 {
        return Err("media decoder produced no frames".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concatenated_binary_frames_preserve_pixels() {
        let mut bytes = &b"P5\n# comment\n2 1\n255\n\x0a\x23P5\n1 1\n255\n\xff"[..];
        assert_eq!(frame(&mut bytes).unwrap().unwrap().as_raw(), &[10, 35]);
        assert_eq!(frame(&mut bytes).unwrap().unwrap().as_raw(), &[255]);
        assert!(frame(&mut bytes).unwrap().is_none());
    }
    #[test]
    fn rejects_truncated_and_invalid_images() {
        assert!(frame(&mut &b"P5\n2 2\n255\nabc"[..]).is_err());
        assert!(frame(&mut &b"P5\n999999 999999\n255\n"[..]).is_err());
        assert!(frame(&mut &b"P6\n1 1\n255\nabc"[..]).is_err());
    }
}

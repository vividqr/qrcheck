#![cfg(feature = "cli")]

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_qrcheck"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn negative_interval_reports_range() {
    let output = run(&["--interval", "-1", "tests/fixtures/static-clean.png"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("between 0.01 and 3600"));
}

#[test]
fn missing_input_has_no_scan_summary() {
    let output = run(&["tests/fixtures/does-not-exist.png"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout.contains("Error:"));
    assert!(!stdout.contains("0 images"));
    assert!(!stdout.contains("decoded ·"));
}

#[test]
fn mixed_inputs_keep_summary() {
    let output = run(&[
        "tests/fixtures/does-not-exist.png",
        "tests/fixtures/static-clean.png",
    ]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(2));
    assert!(stdout.contains("Error:"));
    assert!(stdout.contains("1 decoded ·"));
}

#[test]
#[ignore = "requires FFmpeg"]
fn brief_video_suggests_finer_sampling() {
    let dir = std::env::temp_dir().join(format!("qrcheck-diagnostics-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let video = dir.join("flash.mp4");
    let generated = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-loop",
            "1",
            "-i",
            "tests/fixtures/static-clean.png",
            "-vf",
            "scale=400:400,drawbox=color=black:t=fill:enable='not(between(t,0.3,0.6))'",
            "-t",
            "1",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&video)
        .output()
        .unwrap();
    assert!(
        generated.status.success(),
        "{}",
        String::from_utf8_lossy(&generated.stderr)
    );
    let path = video.to_str().unwrap();
    let output = run(&[path]);
    let finer = run(&[path, "--interval", "0.1"]);
    std::fs::remove_dir_all(&dir).unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("No QR code decoded"), "{stdout}");
    assert!(stdout.contains("--interval 0.1"));
    assert_eq!(
        finer.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&finer.stdout)
    );
    assert!(String::from_utf8_lossy(&finer.stdout).contains("yourcafe.example/menu"));
}

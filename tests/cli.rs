#![cfg(feature = "cli")]
use serde_json::Value;
use std::process::Command;

fn run(args: &[&str], exit: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_qrcheck"))
        .arg("--json")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(exit),
        "{} {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn no_network_and_redacted_wifi() {
    let r = run(
        &["tests/fixtures/static-clean.png", "tests/fixtures/wifi.png"],
        0,
    );
    assert_eq!(r["links_checked"], false);
    assert_eq!(r["files"][1]["codes"][0]["kind"], "wifi");
    assert!(!r.to_string().contains("example-only"));
}

#[test]
fn warning_and_error_status() {
    let r = run(
        &[
            "tests/fixtures/tight-margin.png",
            "tests/fixtures/faded.png",
        ],
        1,
    );
    assert!(r["files"][0]["codes"][0]["issues"][0]
        .as_str()
        .unwrap()
        .contains("Margin"));
    assert!(r["files"][1]["note"].is_string());
    let r = run(&["missing.png", "tests/fixtures/static-clean.png"], 2);
    assert!(r["files"][0]["error"].is_string());
    assert_eq!(r["files"][1]["scanned"], 1);
}

#[test]
#[ignore = "requires Poppler and FFmpeg"]
fn mixed_batch() {
    let r = run(&["tests/fixtures"], 1);
    let files = r["files"].as_array().unwrap();
    let pdf = files.iter().find(|f| f["unit"] == "page").unwrap();
    assert_eq!(pdf["scanned"], 2);
    assert_eq!(pdf["codes"].as_array().unwrap().len(), 3);
    assert_eq!(pdf["codes"][1]["duplicate"], true);
    assert_eq!(pdf["codes"][2]["index"], 2);
    let clip = files.iter().find(|f| f["unit"] == "frame").unwrap();
    assert_eq!(clip["scanned"], 4);
    assert_eq!(clip["codes"].as_array().unwrap().len(), 2);
    assert_eq!(clip["codes"][0]["last_seen_seconds"], 1.0);
    assert_eq!(clip["codes"][1]["seconds"], 3.0);
}

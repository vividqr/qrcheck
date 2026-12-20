#![cfg(feature = "cli")]

use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const FIXTURE: &str = "tests/fixtures/static-clean.png";

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("outputs-{name}"));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&dyn AsRef<OsStr>]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_qrcheck"));
    for a in args {
        c.arg(a.as_ref());
    }
    c.output().unwrap()
}

fn files(out: &Output) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json stdout");
    v["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap().to_string())
        .collect()
}

fn assert_rejected(out: &Output) {
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "stdout must stay empty");
    assert!(!out.stderr.is_empty());
}

#[test]
fn writes_all_reports_and_stdout() {
    let d = dir("ok");
    let (h, j) = (d.join("a.html"), d.join("a.json"));
    let out = run(&[&FIXTURE, &"--json", &"--report", &h, &"--report", &j]);
    assert_eq!(out.status.code(), Some(0));
    assert!(!out.stdout.is_empty());
    assert!(fs::read_to_string(&h).unwrap().contains("<html"));
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&j).unwrap()).unwrap();
    assert_eq!(saved["files"].as_array().unwrap().len(), 1);
}

#[test]
fn duplicate_and_alias_destinations_rejected_before_scanning() {
    let d = dir("dup");
    let a = d.join("r.json");
    let alias = d.join(".").join("r.json");
    assert_rejected(&run(&[&FIXTURE, &"--report", &a, &"--report", &a]));
    assert_rejected(&run(&[&FIXTURE, &"--report", &a, &"--report", &alias]));
    assert!(!a.exists());
}

#[test]
fn missing_parent_leaves_no_partial_outputs() {
    let d = dir("parent");
    let good = d.join("good.json");
    let bad = d.join("missing").join("r.json");
    assert_rejected(&run(&[&FIXTURE, &"--report", &good, &"--report", &bad]));
    assert!(!good.exists());
    assert!(!bad.exists());
}

#[test]
fn existing_paths_are_preserved() {
    let d = dir("existing");
    let old = d.join("old.json");
    fs::write(&old, "precious").unwrap();
    let new = d.join("new.json");
    assert_rejected(&run(&[&FIXTURE, &"--report", &new, &"--report", &old]));
    assert_eq!(fs::read_to_string(&old).unwrap(), "precious");
    assert!(!new.exists());
    // An existing directory is also refused.
    let sub = d.join("sub.html");
    fs::create_dir(&sub).unwrap();
    assert_rejected(&run(&[&FIXTURE, &"--report", &sub]));
    assert!(sub.is_dir());
}

#[test]
fn unsupported_extension_rejected() {
    let d = dir("ext");
    let good = d.join("g.html");
    let bad = d.join("r.txt");
    assert_rejected(&run(&[&FIXTURE, &"--report", &good, &"--report", &bad]));
    assert!(!good.exists() && !bad.exists());
}

#[cfg(unix)]
#[test]
fn unwritable_folder_rejected_without_leftovers() {
    use std::os::unix::fs::PermissionsExt;
    let d = dir("ro");
    let ok = d.join("ok.json");
    let ro = d.join("ro");
    fs::create_dir(&ro).unwrap();
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
    let target = ro.join("r.json");
    let can_write = fs::File::create(&target).is_ok(); // e.g. running as root
    let _ = fs::remove_file(&target);
    if !can_write {
        assert_rejected(&run(&[&FIXTURE, &"--report", &ok, &"--report", &target]));
        assert!(!ok.exists());
    }
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn overlapping_directory_inputs_scan_each_file_once() {
    let d = dir("overlap");
    let sub = d.join("sub");
    fs::create_dir(&sub).unwrap();
    fs::copy(FIXTURE, sub.join("code.png")).unwrap();
    let dotted = d.join("sub").join("..").join("sub");
    let out = run(&[&d, &sub, &dotted, &"--json"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(files(&out).len(), 1, "{:?}", files(&out));
}

#[test]
fn explicit_file_inside_scanned_directory_is_not_repeated() {
    let d = dir("explicit");
    let img = d.join("code.png");
    fs::copy(FIXTURE, &img).unwrap();
    let dotted = d.join(".").join("code.png");
    let out = run(&[&img, &d, &dotted, &"--json"]);
    assert_eq!(files(&out).len(), 1, "{:?}", files(&out));
}

#[test]
fn distinct_copies_are_both_scanned() {
    let d = dir("copies");
    fs::copy(FIXTURE, d.join("a.png")).unwrap();
    fs::copy(FIXTURE, d.join("b.png")).unwrap();
    let out = run(&[&d, &"--json"]);
    assert_eq!(files(&out).len(), 2);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["files"][1]["codes"][0]["duplicate"], true);
}

#[cfg(unix)]
#[test]
fn symlink_alias_is_deduplicated_but_copy_is_not() {
    let d = dir("symlink");
    let real = d.join("real.png");
    fs::copy(FIXTURE, &real).unwrap();
    let link = d.join("link.png");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let copy = d.join("copy.png");
    fs::copy(FIXTURE, &copy).unwrap();
    let out = run(&[&real, &link, &copy, &"--json"]);
    assert_eq!(files(&out).len(), 2);
}

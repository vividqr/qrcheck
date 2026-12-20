use qrcheck::image::{analyze, Level, Luma};

fn load(name: &str) -> (usize, usize, Vec<u8>) {
    let img = image::open(format!("tests/fixtures/{name}.png"))
        .expect("fixture")
        .to_luma8();
    (img.width() as usize, img.height() as usize, img.into_raw())
}

fn run(name: &str) -> qrcheck::image::ImageReport {
    let (width, height, pixels) = load(name);
    analyze(&Luma {
        width,
        height,
        pixels: &pixels,
    })
}

#[test]
fn reads_a_clean_code_with_a_good_margin() {
    let r = run("static-clean");
    assert!(r.decoded);
    assert_eq!(r.content.as_deref(), Some("https://yourcafe.example/menu"));
    assert_eq!(r.quality.contrast_level, Level::Good);
    assert_eq!(r.quality.quiet_zone_level, Level::Good);
    assert!(!r.inverted);
}

#[test]
fn reads_a_tilted_blurred_photo_of_a_printed_card() {
    for name in ["static-photo", "dynamic-photo"] {
        let r = run(name);
        assert!(r.decoded, "{name}");
        assert_eq!(r.quality.quiet_zone_level, Level::Good, "{name}");
        assert!(
            r.quality.frame_share > 0.1 && r.quality.frame_share < 0.3,
            "{name}"
        );
    }
}

#[test]
fn flags_light_on_dark_codes() {
    let r = run("inverted");
    assert!(r.decoded);
    assert!(r.inverted);
}

#[test]
fn flags_artwork_running_up_to_the_code() {
    let r = run("tight-margin");
    assert!(r.decoded);
    assert_eq!(r.quality.quiet_zone_level, Level::Bad);
}

#[test]
fn explains_a_faded_unreadable_print_by_its_contrast() {
    let r = run("faded");
    assert!(!r.decoded);
    assert!(r.content.is_none());
    assert_eq!(r.quality.contrast_level, Level::Bad);
}

#[test]
fn returns_the_whole_payload_for_non_links() {
    let r = run("wifi");
    assert_eq!(
        r.content.as_deref(),
        Some("WIFI:T:WPA;S:Cafe Guest;P:example-only;;")
    );
}

#[test]
fn an_empty_photo_finds_nothing() {
    let pixels = vec![255u8; 300 * 200];
    let r = analyze(&Luma {
        width: 300,
        height: 200,
        pixels: &pixels,
    });
    assert!(!r.decoded && !r.code_found);
}

use qrcheck::image::{analyze_all, Luma};

#[test]
fn finds_repeated_codes_at_distinct_positions() {
    let code = image::open("tests/fixtures/static-clean.png")
        .unwrap()
        .to_luma8();
    let (w, h) = (code.width() as usize, code.height() as usize);
    let width = w * 2 + 40;
    let mut pixels = vec![255; width * h];
    for y in 0..h {
        for x in 0..w {
            pixels[y * width + x] = code.get_pixel(x as u32, y as u32)[0];
            pixels[y * width + w + 40 + x] = code.get_pixel(x as u32, y as u32)[0];
        }
    }
    let results = analyze_all(&Luma {
        width,
        height: h,
        pixels: &pixels,
    });
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].report.content, results[1].report.content);
}

#[test]
fn blank_image_has_no_results() {
    let pixels = vec![255; 500 * 500];
    assert!(analyze_all(&Luma {
        width: 500,
        height: 500,
        pixels: &pixels
    })
    .is_empty());
}

#[test]
fn single_code_is_not_duplicated_across_scales() {
    let code = image::open("tests/fixtures/static-clean.png")
        .unwrap()
        .to_luma8();
    let (width, height) = (code.width() as usize, code.height() as usize);
    let results = analyze_all(&Luma {
        width,
        height,
        pixels: code.as_raw(),
    });
    assert_eq!(results.len(), 1);
}

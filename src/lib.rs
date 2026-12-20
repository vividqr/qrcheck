//! qrcheck: works out why a printed QR code stopped working.
//!
//! The browser hands over a greyscale photo ([`image::analyze`]); the server follows the link and
//! hands back each request it made ([`link::judge`]). Everything here is pure, so the same code runs
//! in WebAssembly on vividqr.app and in the `qrcheck` command-line tool.

pub mod image;
pub mod link;

use wasm_bindgen::prelude::*;

/// Reads the code in a greyscale photo. Returns an `ImageReport` with a `payload` field, as JSON.
#[wasm_bindgen(js_name = analyzeImage)]
pub fn analyze_image(width: usize, height: usize, pixels: &[u8]) -> Result<String, JsError> {
    if width == 0 || height == 0 || pixels.len() != width * height {
        return Err(JsError::new("pixels must hold width x height bytes"));
    }
    Ok(image_json(&image::Luma {
        width,
        height,
        pixels,
    }))
}

/// Judges a redirect chain given as a JSON array of hops. Returns a `LinkReport` as JSON, or `null` for an empty chain.
#[wasm_bindgen(js_name = judgeLink)]
pub fn judge_link(hops_json: &str) -> Result<String, JsError> {
    let hops: Vec<link::Hop> =
        serde_json::from_str(hops_json).map_err(|e| JsError::new(&e.to_string()))?;
    Ok(serde_json::to_string(&link::judge(&hops)).expect("report serialises"))
}

/// Classifies decoded text (link, Wi-Fi, contact, ...). Returns a `Payload` as JSON.
#[wasm_bindgen(js_name = classifyPayload)]
pub fn classify_payload(content: &str) -> String {
    serde_json::to_string(&link::classify(content)).expect("payload serialises")
}

pub fn image_json(img: &image::Luma) -> String {
    let report = image::analyze(img);
    let payload = report.content.as_deref().map(link::classify);
    let mut value = serde_json::to_value(&report).expect("report serialises");
    value["payload"] = serde_json::to_value(payload).expect("payload serialises");
    value.to_string()
}

# qrcheck

Find QR codes in artwork, catalogues and video before they go out. Built with Rust using the scanner behind [VividQR](https://www.vividqr.app/qr-code-stopped-working).

## Quick start

Build with stable Rust and Cargo. Images work directly. For PDFs install Poppler (`pdftoppm`). For video install FFmpeg. On macOS use `brew install poppler ffmpeg`. On Debian or Ubuntu use `sudo apt install poppler-utils ffmpeg`.

```sh
cargo install --path . --locked
qrcheck tests/fixtures/static-clean.png
qrcheck tests/fixtures/catalogue.pdf --report catalogue.html
qrcheck tests/fixtures/clip.mp4 --interval 0.5 --json
qrcheck tests/fixtures --report batch.html --report batch.json
```

The last example returns status 1 because the fixtures include deliberately poor artwork. Choose fresh report names each time. For a local build without installation use `cargo run --release --locked -- tests/fixtures/clip.mp4`.

## What gets checked

- PNG, JPEG and WebP images. Transparent pixels are composited onto white. Animated WebP is treated as a still.
- PDF pages rendered at 180 dpi, one page at a time. Each decoded QR gets a separate entry, including repeated URLs.
- MP4, M4V, MOV, WebM, MKV and AVI files supported by your FFmpeg build. The default interval is one second. Use `--interval 0.25` for four samples per second. Consecutive samples of the same payload merge into one appearance. Times indicate the first and last sampled detections, bounds describe the first detection and quality reflects the worst sample. A brief appearance may be missed.
- Multiple paths and recursive folders. Unsupported extensions inside folders are skipped. The scanner flags later occurrences of the same URL across the batch. Repetition alone does not fail a scan.
- Contrast below 50%, inverted codes and uncertain or narrow margins. The CLI targets four clear modules and allows 0.25 module for measurement error. A module is one small square in the QR pattern. Rotation, perspective and rasterization affect estimates.
- JSON includes one-based page or sample indices and pixel coordinates. Images use index 1. HTML reports are self-contained and printable.

**Check the expected count and test a physical proof.** A scan lists successfully decoded codes. It can miss damaged, small or obscured codes, including on a page where other codes decode. It cannot certify print quality or verify that a working URL is the intended destination.

## Links and privacy

Scanning is offline by default. For trusted inputs only, `qrcheck flyer.png --check-links` sends GET requests to the encoded HTTP(S) destinations and follows redirects, up to eight requests per distinct URL. Requests can count as visits or activate links. The checker filters local addresses and rejects credentials and nonstandard ports. A blocked or unreachable result needs manual review. A successful response may still show an error page.

Reports contain filenames and complete decoded web URLs, including any query tokens. Review them before sharing. Wi-Fi passwords, contact details and other non-URL payloads are omitted. Run the CLI only on local files you trust.

## Exit status

| Code | Meaning |
|---|---|
| 0 | At least one code decoded in each file and no warnings |
| 1 | Quality or destination warning, or a file with no decoded codes |
| 2 | Invalid arguments, empty directory, read, decoder or report error |

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored  # includes Poppler and FFmpeg integration
cargo check --lib --locked --no-default-features
```

The library retains VividQR's single-image and WASM entry points. Use `qrcheck::image::analyze_all` for multiple locations. The CLI is enabled by default. Disable default features for library-only builds.

The starting Rust code and PNG fixtures came from VividQR's qrcheck crate at revision 5e56899. The sample PDF and clip use those synthetic fixtures. This local development repository has no public license yet. Crate publication is disabled.

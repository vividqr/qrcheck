# qrcheck

[![CI](https://github.com/vividqr/qrcheck/actions/workflows/ci.yml/badge.svg)](https://github.com/vividqr/qrcheck/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/vividqr/qrcheck/blob/main/LICENSE)
[![Latest release](https://img.shields.io/github/v/release/vividqr/qrcheck)](https://github.com/vividqr/qrcheck/releases/latest)

Scan QR codes in images, PDFs and videos before you print or publish. Catch low contrast, tight margins, repeated URLs and broken links with a local Rust CLI.

**Checking a catalogue?** See which page contains each code. **Reviewing a video?** Find the timestamps where a code was readable. Export a printable HTML report for a designer or JSON for a CI job.

```sh
npx qrcheck flyer.png
qrcheck catalogue.pdf --report review.html
qrcheck promo.mp4 --interval 0.5 --json
```

Scans run offline by default. Add `--check-links` to visit destinations in trusted files. PDF and video scans need [extra tools](https://github.com/vividqr/qrcheck#dependencies).

![qrcheck scans two PDF pages, flags a narrow margin and reports video timestamps](https://raw.githubusercontent.com/vividqr/qrcheck/main/docs/demo.gif)

For a single photo, try the [free VividQR checker](https://www.vividqr.app/qr-code-stopped-working). If you need a new code, [create an editable QR code with VividQR](https://www.vividqr.app/).

## Install

| Distribution | Command |
| --- | --- |
| [Homebrew](https://github.com/vividqr/homebrew-tap) on macOS and Linux | `brew install vividqr/tap/qrcheck` |
| [npm](https://www.npmjs.com/package/qrcheck) for a single run | `npx qrcheck flyer.png` |
| [crates.io](https://crates.io/crates/qrcheck) with Rust | `cargo install qrcheck --locked` |

Download the archive for your platform from the [latest release](https://github.com/vividqr/qrcheck/releases/latest), extract it and put `qrcheck` on your `PATH`.

| Platform | Archive |
|---|---|
| Linux x64 (GNU) | [`qrcheck-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/vividqr/qrcheck/releases/latest/download/qrcheck-x86_64-unknown-linux-gnu.tar.gz) |
| Linux arm64 (GNU) | [`qrcheck-aarch64-unknown-linux-gnu.tar.gz`](https://github.com/vividqr/qrcheck/releases/latest/download/qrcheck-aarch64-unknown-linux-gnu.tar.gz) |
| macOS Apple Silicon | [`qrcheck-aarch64-apple-darwin.tar.gz`](https://github.com/vividqr/qrcheck/releases/latest/download/qrcheck-aarch64-apple-darwin.tar.gz) |
| macOS Intel | [`qrcheck-x86_64-apple-darwin.tar.gz`](https://github.com/vividqr/qrcheck/releases/latest/download/qrcheck-x86_64-apple-darwin.tar.gz) |
| Windows x64 | [`qrcheck-x86_64-pc-windows-msvc.zip`](https://github.com/vividqr/qrcheck/releases/latest/download/qrcheck-x86_64-pc-windows-msvc.zip) |

To build with stable Rust, run the following from the repository root.

```sh
cargo install --path . --locked
```

For a local build without installation use `cargo run --release --locked -- <path>`.

### Dependencies

Images work directly. PDFs need Poppler (`pdftoppm`) and video needs FFmpeg.

```sh
# macOS
brew install poppler ffmpeg

# Debian or Ubuntu
sudo apt install poppler-utils ffmpeg
```

## Quick demo

Scan the [two-page sample catalogue](https://github.com/vividqr/qrcheck/blob/main/tests/fixtures/catalogue.pdf) from the repository root.

```sh
qrcheck tests/fixtures/catalogue.pdf
```

```text
tests/fixtures/catalogue.pdf  (2 pages)
  page 1  https://yourcafe.example/menu
  page 1  https://yourcafe.example/menu (duplicate)
  page 2  wifi
3 decoded · 0 with issues · 1 repeated URL · offline
```

Try the image, video and batch examples from the same directory.

```sh
qrcheck tests/fixtures/static-clean.png
qrcheck tests/fixtures/catalogue.pdf --report catalogue.html
qrcheck tests/fixtures/clip.mp4 --interval 0.5 --json
qrcheck tests/fixtures --report batch.html --report batch.json
```

The last example returns status 1 because the fixtures include deliberately poor artwork. Choose distinct, unused report names in existing folders. qrcheck checks all report paths before scanning.

If you pass both a folder and a file inside it, qrcheck scans the file once. Separate copies still count as separate inputs.

## What gets checked

- PNG, JPEG and WebP images. Transparent pixels are composited onto white. Animated WebP is treated as a still.
- PDF pages rendered at 180 dpi, one page at a time. Each decoded QR gets a separate entry, including repeated URLs.
- MP4, M4V, MOV, WebM, MKV and AVI files supported by your FFmpeg build. The default interval is one second. Use `--interval 0.25` for four samples per second. Consecutive samples of the same payload merge into one appearance. Times indicate the first and last sampled detections, bounds describe the first detection and quality reflects the worst sample. A brief appearance may be missed.
- Multiple paths and recursive folders. Unsupported extensions inside folders are skipped. The scanner flags later occurrences of the same URL across the batch. Repetition alone does not fail a scan.
- Contrast below 50%, inverted codes and uncertain or narrow margins. The CLI targets four clear modules and allows 0.25 module for measurement error. A module is one small square in the QR pattern. Rotation, perspective and rasterization affect estimates.
- JSON includes one-based page or sample indices and pixel coordinates. Images use index 1. HTML reports are self-contained and printable.

## Limitations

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

## GitHub Actions

Run [QR Preflight by VividQR](https://github.com/marketplace/actions/qr-preflight-by-vividqr) after checkout on a Linux or macOS runner. The action downloads the latest stable scanner by default. Set `version` to pin a specific release.

```yaml
- uses: vividqr/qrcheck-action@v1.0.1
  with:
    path: artwork/
    report: qr-report.html
```

## Development

The [GitHub README](https://github.com/vividqr/qrcheck#readme) also ships on npm and crates.io. After editing the introduction or bumping the Cargo version, run `python3 scripts/sync-metadata.py` with Python 3.11 or later. CI checks the summaries and the packaged README.


```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked -- --include-ignored  # includes Poppler and FFmpeg integration
cargo check --lib --locked --no-default-features
```

The library retains VividQR's single-image and WASM entry points. Use `qrcheck::image::analyze_all` for multiple locations. The CLI is enabled by default. Disable default features for library-only builds.

## Credits and license

qrcheck grew out of the Rust scanner built for [VividQR](https://www.vividqr.app/). The PDF and video examples use synthetic data.

Released under the [MIT license](https://github.com/vividqr/qrcheck/blob/main/LICENSE).

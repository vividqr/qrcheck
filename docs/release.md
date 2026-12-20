This release brings the same examples, demo and installation guide to GitHub, [npm](https://www.npmjs.com/package/qrcheck) and [crates.io](https://crates.io/crates/qrcheck). The scanner is unchanged.

Scan QR codes in images, PDF catalogues and video clips. Detect repeated URLs, check contrast and margins, and export a printable HTML report or JSON. Scans run offline unless you pass `--check-links`.

### Choose your download

| System | Archive |
| --- | --- |
| macOS, Apple Silicon | `qrcheck-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `qrcheck-x86_64-apple-darwin.tar.gz` |
| Windows, x64 | `qrcheck-x86_64-pc-windows-msvc.zip` |
| Linux, x64 (GNU) | `qrcheck-x86_64-unknown-linux-gnu.tar.gz` |
| Linux, ARM64 (GNU) | `qrcheck-aarch64-unknown-linux-gnu.tar.gz` |

Check the archive against `SHA256SUMS`, extract it and run `./qrcheck --help` or `.\qrcheck.exe --help` on Windows. The binaries are unsigned. Images work directly. Install Poppler for PDFs and FFmpeg for videos.

```sh
qrcheck artwork.png
qrcheck catalogue.pdf --report results.html
qrcheck video.mp4 --interval 0.5 --json
```

Video sampling may miss brief appearances. Always compare the number of decoded codes with your expected count.

[Usage and examples](https://github.com/vividqr/qrcheck#quick-demo) · [Check a photo with VividQR](https://www.vividqr.app/qr-code-stopped-working)

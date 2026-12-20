qrcheck 0.1.2 makes batch scans and report exports more predictable.

- Each input path is scanned once, even when you pass both a file and its folder. Separate copies still count toward repeated URLs.
- Report destinations are checked before scanning. A duplicate path or missing folder stops the run without leaving a partial set of reports.
- When a video scan finds no QR code, qrcheck suggests how to sample more frequently.
- Negative sampling intervals now show the allowed range.
- Missing files show the error without misleading zero counts. Mixed batches still summarize the files scanned.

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

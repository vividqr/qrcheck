# qrcheck

Check QR codes in images, PDFs and sampled video frames locally.

```sh
npx qrcheck --help
npx qrcheck image.png
```

Requires Node.js 16 or newer. Bundled binaries support macOS (Intel and Apple Silicon), Linux GNU (x64 and arm64), and Windows x64. PDFs require Poppler (`pdftoppm`). Video requires FFmpeg on PATH.

Built for [VividQR](https://www.vividqr.app/). Try the [free web checker](https://www.vividqr.app/qr-code-stopped-working) or see the [source and releases](https://github.com/slawekradzyminski/qrcheck).

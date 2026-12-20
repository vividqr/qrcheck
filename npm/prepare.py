#!/usr/bin/env python3
"""Prepare a bundled npm package from verified release archives."""
import hashlib
import json
from pathlib import Path
import re
import sys
import tarfile
import zipfile

TARGETS = (
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "aarch64-unknown-linux-gnu",
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
)


def main():
    if len(sys.argv) != 3 or not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", sys.argv[2]):
        sys.exit("Usage: prepare.py DIST_PATH VERSION (without v)")
    dist = Path(sys.argv[1])
    root = Path(__file__).resolve().parent
    sums = {}
    for line in (dist / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-fA-F]{64})\s+\*?([^\s/\\]+)", line)
        if not match or match[2] in sums:
            sys.exit("Invalid or duplicate checksum entry")
        sums[match[2]] = match[1].lower()
    binaries = {}
    license_data = None
    for target in TARGETS:
        windows = target.endswith("windows-msvc")
        name = f"qrcheck-{target}." + ("zip" if windows else "tar.gz")
        data = (dist / name).read_bytes()
        if sums.get(name) != hashlib.sha256(data).hexdigest():
            sys.exit(f"Checksum mismatch: {name}")
        import io
        binary = "qrcheck.exe" if windows else "qrcheck"
        if windows:
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                executable = archive.read(binary)
                license_bytes = archive.read("LICENSE")
        else:
            with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
                executable = archive.extractfile(binary).read()
                license_bytes = archive.extractfile("LICENSE").read()
        license_bytes = license_bytes.replace(b"\r\n", b"\n")
        if license_data is not None and license_data != license_bytes:
            sys.exit("Release licenses differ")
        license_data = license_bytes
        binaries[target] = (binary, executable)
    package = json.loads((root / "package.json").read_text())
    package["version"] = sys.argv[2]
    (root / "README.md").write_bytes((root.parent / "README.md").read_bytes())
    for target, (binary, executable) in binaries.items():
        path = root / "bin" / target / binary
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(executable)
        path.chmod(0o755)
    (root / "LICENSE").write_bytes(license_data)
    (root / "package.json").write_text(json.dumps(package, indent=2) + "\n")


if __name__ == "__main__":
    main()

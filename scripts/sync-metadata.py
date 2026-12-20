#!/usr/bin/env python3
"""Use the first plain-text README paragraph as the registry summary."""
import argparse
import json
from pathlib import Path
import re
import sys
import tomllib

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--check", action="store_true", help="Fail instead of writing changes")
args = parser.parse_args()
readme = (root / "README.md").read_text()
summary = next(p for p in readme.split("\n\n") if p and p[0].isalpha())
if len(summary) > 200 or any(c in summary for c in '\n[]*`'):
    sys.exit("Keep the README introduction under 200 characters on one plain-text line.")
for url in re.findall(r'\]\(([^)]+)\)', readme):
    if not url.startswith("https://"):
        sys.exit(f"Use an absolute HTTPS link for registry readers: {url}")

cargo = (root / "Cargo.toml").read_text()
cargo, edits = re.subn(r'^description = .+$', lambda _: 'description = ' + json.dumps(summary, ensure_ascii=False), cargo, count=1, flags=re.M)
if not edits:
    sys.exit("Missing Cargo package description")
meta = tomllib.loads(cargo)["package"]
npm = json.loads((root / "npm/package.json").read_text())
for key in ("name", "version", "description", "license", "homepage", "keywords"):
    npm[key] = meta[key]
npm["repository"]["url"] = "git+" + meta["repository"] + ".git"
expected = {"Cargo.toml": cargo, "npm/package.json": json.dumps(npm, indent=2, ensure_ascii=False) + "\n"}
for path, value in expected.items():
    if (root / path).read_text() != value:
        if args.check:
            sys.exit(f"{path} is out of sync. Run python3 scripts/sync-metadata.py")
        (root / path).write_text(value)

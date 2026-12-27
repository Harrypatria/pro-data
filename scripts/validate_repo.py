#!/usr/bin/env python3
"""Dependency-light static checks for the senior-data repository."""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
errors: list[str] = []
checks: list[str] = []


def check(condition: bool, message: str) -> None:
    if condition:
        checks.append(message)
    else:
        errors.append(message)


# Parse every JSON file and ensure local JSON Schema references resolve.
json_files = sorted(ROOT.rglob("*.json"))
parsed: dict[Path, object] = {}
for path in json_files:
    try:
        parsed[path] = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001 - report malformed input precisely
        errors.append(f"Invalid JSON {path.relative_to(ROOT)}: {exc}")
check(len(parsed) == len(json_files), f"Parsed {len(parsed)}/{len(json_files)} JSON files")

for path, value in parsed.items():
    if not path.name.endswith(".schema.json"):
        continue
    if not isinstance(value, dict):
        errors.append(f"Schema is not a JSON object: {path.relative_to(ROOT)}")
        continue
    refs = []
    def walk(node: object) -> None:
        if isinstance(node, dict):
            ref = node.get("$ref")
            if isinstance(ref, str) and ref.startswith("./"):
                refs.append(ref)
            for child in node.values():
                walk(child)
        elif isinstance(node, list):
            for child in node:
                walk(child)
    walk(value)
    for ref in refs:
        target = (path.parent / ref.split("#", 1)[0]).resolve()
        if not target.exists():
            errors.append(f"Unresolved schema ref in {path.relative_to(ROOT)}: {ref}")
check(True, "Checked local JSON Schema references")

# Check relative Markdown links and image paths; ignore URL, mailto, and anchors.
md_files = sorted(ROOT.rglob("*.md"))
link_pattern = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
for path in md_files:
    content = path.read_text(encoding="utf-8")
    for raw in link_pattern.findall(content):
        target = raw.strip().split()[0].strip("<>")
        if not target or target.startswith(("https://", "http://", "mailto:", "#", "data:")):
            continue
        target_path = (path.parent / target.split("#", 1)[0]).resolve()
        if not target_path.exists():
            errors.append(f"Broken Markdown link in {path.relative_to(ROOT)}: {target}")
check(True, f"Scanned {len(md_files)} Markdown files for broken relative links")

# Ensure core workflow skills and expected Rust crates are present.
required_skills = {"ingest", "profile", "explore", "test", "model", "explain", "verify"}
found_skills = {p.parent.name.removeprefix("senior-data-") for p in (ROOT / "skills").glob("senior-data-*/SKILL.md")}
check(required_skills <= found_skills, "All seven core skill definitions exist")
required_crates = {"senior-data-cli", "senior-data-core", "senior-data-validation", "senior-data-provenance"}
found_crates = {p.name for p in (ROOT / "crates").iterdir() if p.is_dir()}
check(required_crates <= found_crates, "All four Rust workspace crates exist")

# Catch the specific CLI import/dependency contract that was previously missing.
cli_manifest = (ROOT / "crates/senior-data-cli/Cargo.toml").read_text(encoding="utf-8")
cli_source = (ROOT / "crates/senior-data-cli/src/main.rs").read_text(encoding="utf-8")
check("uuid.workspace = true" in cli_manifest and "use uuid::Uuid;" in cli_source,
      "CLI uuid import has a declared workspace dependency")

# Ensure the Rust source has no obvious merge-conflict markers.
conflicts = []
for path in ROOT.rglob("*.rs"):
    text = path.read_text(encoding="utf-8")
    if any(marker in text for marker in ("<<<<<<<", ">>>>>>>", "=======")):
        conflicts.append(str(path.relative_to(ROOT)))
check(not conflicts, "No merge-conflict markers in Rust source")

for item in checks:
    print(f"PASS: {item}")
for item in errors:
    print(f"FAIL: {item}", file=sys.stderr)
print(f"\nResult: {len(checks)} checks passed; {len(errors)} failures.")
sys.exit(1 if errors else 0)

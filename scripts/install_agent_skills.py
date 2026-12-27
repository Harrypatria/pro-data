#!/usr/bin/env python3
"""Mirror canonical senior-data Agent Skills into common agent harness directories."""
from __future__ import annotations
import argparse
import shutil
from pathlib import Path

TARGETS = {
    "claude": ".claude/skills",
    "codex": ".agents/skills",
    "cursor": ".cursor/skills",
    "gemini": ".gemini/skills",
    "opencode": ".agents/skills",
    "copilot": ".github/skills",
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", type=Path, default=Path.cwd())
    parser.add_argument("--hosts", nargs="+", choices=sorted(TARGETS), default=list(TARGETS))
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    source = root / "skills"
    skill_dirs = sorted(p for p in source.iterdir() if p.is_dir() and (p / "SKILL.md").is_file())
    if not skill_dirs:
        parser.error(f"No valid skills found in {source}")
    target_root = args.target.resolve()
    for host in args.hosts:
        destination = target_root / TARGETS[host]
        for skill in skill_dirs:
            dest = destination / skill.name
            print(f"{'Would install' if args.dry_run else 'Installing'} {skill.name} -> {dest}")
            if not args.dry_run:
                dest.parent.mkdir(parents=True, exist_ok=True)
                if dest.exists():
                    shutil.rmtree(dest)
                shutil.copytree(skill, dest)
    print(f"{len(skill_dirs)} skills; {len(args.hosts)} harness targets; dry_run={args.dry_run}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())

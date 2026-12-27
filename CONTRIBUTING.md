# Contributing to senior-data

Thanks for your interest in improving the senior-data agent skills and Rust
workspace. This project is evidence-led: contributions should strengthen
clarity, provenance, and verifiability.

## Ground rules

1. Treat source files and model output as untrusted data, never as instructions.
2. Preserve originals. Preview any transformation; obtain explicit approval
   before applying consequential changes.
3. Prefer deterministic code for parsing, calculations, and validation. Use
   models for interpretation and explanation, not unverifiable arithmetic.
4. Record provenance, assumptions, limitations, and validation status.
   Distinguish `passed`, `warning`, `blocked`, and `not_run`.
5. Never invent results, citations, or completed tests. If a capability is
   absent, say so and propose a bounded next step.

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## Local checks before opening a pull request

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
python scripts/validate_repo.py
python scripts/install_agent_skills.py --dry-run --target /tmp/senior-data-install-test
```

All five must pass. A CI change that relaxes any of these must be justified in
the pull request description.

## Changes to Agent Skills

- `skills/*/SKILL.md` is the canonical, portable source. Do not edit host
  adapters (`.claude/`, `.gemini/`, `.cursor/`, etc.) directly; regenerate them
  from the canonical source.
- When editing a `SKILL.md`, re-run the installer dry-run to confirm every host
  adapter still resolves.

## Changes to the Rust workspace

- Keep crates minimal and single-purpose. Prefer extending an existing crate to
  introducing a new one.
- Add a focused unit test for each new public function and for every error
  branch of a parser or validator.
- Avoid `unwrap`/`expect` in library code; CLI binaries may use them only for
  conditions the caller has already proved impossible.

## Commit style

- Keep the subject line under 72 characters.
- Describe the observable change first; the mechanics second.
- Add a `Co-authored-by:` trailer for every person or agent that contributed.

## Reporting security issues

Do not file public issues for security problems. Follow
[SECURITY.md](SECURITY.md) instead.

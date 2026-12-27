# Changelog

## 0.2.0 — 2026-12-27 — rename to senior-data

- Renamed npm package from the scoped `@harrypatria/pro-data` placeholder and unscoped `pro-data` line to **`senior-data`**. The old `@harrypatria/pro-data` package was unpublished.
- Renamed the CLI bin from `pro-data` to `senior-data`. Install snippet is now `npx senior-data@0.2.0 install`.
- Renamed Rust workspace crates: `crates/senior-data-{cli,core,provenance,validation}` (previously `pro-data-*`). Rust imports updated to `senior_data_*`.
- Renamed Agent Skills directories: `skills/senior-data-{ingest,profile,explore,test,model,explain,verify}` and `skills/using-senior-data` (previously `pro-data-*` / `using-pro-data`).
- Renamed the plugin manifest to `senior-data-manifest.json`.
- Updated `package.json` metadata (`homepage`, `repository.url`, `bugs.url`) to point at `github.com/Harrypatria/senior-data`.
- Updated plugin manifests under `.claude-plugin`, `.codex-plugin`, `.cursor-plugin`, and the `.opencode` / Gemini / Copilot adapters to the new names.
- No behavioural changes. `cargo test --workspace` (5/5 pass), `tests/test_installer.py` (3/3 pass), and `scripts/validate_repo.py` (7/7 pass) all green on the renamed tree.

Breaking: anyone who installed `pro-data` must switch to `npx senior-data`; Rust downstream consumers must update crate names and `use` paths.

## Unreleased — interoperability and handoff update

- Added `using-senior-data` as a portable entry/router skill for the seven core analytical skills.
- Added Claude Code, Codex, Cursor, Gemini CLI, OpenCode, and GitHub Copilot repository adapters/instructions.
- Added a safe skill-mirroring installer and black-box tests for dry-run, idempotent installation, and selective host installation.
- Added a senior-data ↔ Senior FDE interoperability guide that separates software-delivery gates from analytical validation gates.
- Expanded `prompt.md` into an implementation and finalisation brief for Claude Code in VS Code, including a CSV vertical slice, agent-skill quality, plugin compatibility, security, test, documentation, and release requirements.
- Added lowercase `readme.md` alongside canonical `README.md` for the requested filename compatibility.
- Attempted Rust formatting, Clippy, unit/integration/doc tests, and build. These remain blocked because neither `rustc` nor `cargo` is installed and DNS/network access to the Rust distribution host is unavailable. See `VALIDATION_REPORT.md`.

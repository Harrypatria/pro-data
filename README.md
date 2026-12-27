# pro-data

**From raw data to defensible decisions.**

pro-data is a Rust-first, learning-oriented data and research agent scaffold for beginner and intermediate users. It combines portable Agent Skills, bounded specialist agents, deterministic validation, evidence provenance, reproducibility, and lightweight HTML reporting.

> Status: development scaffold / reference implementation. It is not production-ready, and no statistical, security, privacy, or governance claim should be treated as independently certified until the relevant tests and reviews have been completed.

## Product principles

1. Frame the question before selecting a method.
2. Preserve source data; transformations create new, traceable artifacts.
3. Deterministic code performs calculations and validation; language models coordinate and explain.
4. Every material finding links to evidence, method, assumptions, limitations, and provenance.
5. Validation is a system service, not an optional agent opinion.
6. Teach users while helping them complete real work.
7. Default to local, read-only, least-privilege execution.
8. Allow backtracking and user approval at consequential steps.

## P0–P2 delivered together

- **P0:** Frame, Method, Repair, Review; analysis-plan workflow; evidence registry; validation contracts; reversible transformation records.
- **P1:** Guide, Context, Decide, Deliver; project memory; provenance graph; decision records; report templates.
- **P2:** Coach, Source, Benchmark; learning progression; source records; golden datasets and evaluation harness.

All three phases are represented in the repository simultaneously. The implementation is a starter scaffold: connectors, model execution, external evidence retrieval, authentication, and production-grade persistence require environment-specific completion.

## Install

```bash
npx senior-data install              # mirrors skills/ into all six host dirs
npx senior-data install --host claude --target .
npx senior-data install --dry-run
```

Published on npm as [`senior-data`](https://www.npmjs.com/package/senior-data). Installer source: [`cli/index.mjs`](cli/index.mjs). It copies only the eight `skills/` directories into the host adapter paths (`.claude/skills/`, `.codex/skills/`, `.cursor/skills/`, `.gemini/skills/`, `.opencode/skills/`, `.github/skills/`). It does not install the Rust CLI; build that with `cargo build -p pro-data-cli` from a repo clone.

## Without vs. with pro-data — at a glance

Every row below links to a short, concrete before/after on the same four-column household meter CSV ([`tutorials/household-energy/data/meter.csv`](tutorials/household-energy/data/meter.csv)). Each "with" artifact is actual CLI output captured in [`tutorials/household-energy/outputs/`](tutorials/household-energy/outputs/), not a mock-up.

| Skill | Without | With (significant difference) |
|---|---|---|
| [pro-data-ingest](tutorials/without-vs-with/pro-data-ingest.md) | "I loaded meter.csv. 10 rows." | Canonical path, UTF-8 check, byte count, SHA-256, immutable `source_id`; 50 MiB default size guard rejects oversized files before any model sees them. |
| [pro-data-profile](tutorials/without-vs-with/pro-data-profile.md) | "Looks good — numbers and dates." | `duplicate_rows: 1`, `missing: 1` on `reading_kwh`, `candidate_id_columns: []` (M-001 duplicate rejects `meter_id` as a key), `max: 9999.9` surfaced not hidden. |
| [pro-data-explore](tutorials/without-vs-with/pro-data-explore.md) | "M-006 uses 9999.9 kWh — big consumer." | Refuses the claim because the profile flagged 9999.9 as a candidate sentinel; the sentence a reviewer would have caught never leaves the pipeline. |
| [pro-data-test](tutorials/without-vs-with/pro-data-test.md) | "Average is 1254.5 kWh." | Battery output with `overall_status: "warning"`: `sample_size` Passed (n=9), `descriptive` Warning (sd 3280 >> mean 1254), `outliers_iqr` Warning (1 point outside 5.65–341.25). Assumptions are stamped on every outcome. |
| [pro-data-model](tutorials/without-vs-with/pro-data-model.md) | "Ran a regression. p=0.03. Economy7 uses more." | `AnalysisPlan` with explicit `method_rationale`, `success_criteria`, `assumptions_to_confirm` (including the 9999.9 sentinel), `limitations`, `approval_required: true`, `status: "proposed"`. Nothing runs until the sentinel question is answered. |
| [pro-data-explain](tutorials/without-vs-with/pro-data-explain.md) | "Economy7 households use more — move standard-tariff households over." | A paragraph tied only to profile cells and check outcomes; refuses to make a tariff claim while the check is warning and the sentinel assumption is unconfirmed. |
| [pro-data-verify](tutorials/without-vs-with/pro-data-verify.md) | "Ready to send?" → "Yes." | Verification record enumerates every `success_criterion` + `assumption_to_confirm`, labels each `passed` / `warning` / `blocked` / `not_run`, and returns overall `blocked` here. The vibes-based "yes" would have shipped a wrong recommendation. |
| [using-pro-data](tutorials/without-vs-with/using-pro-data.md) | Model picks whichever skill it feels like. | Entry contract routes through the correct subset of the seven skills in order, skips irrelevant ones with a one-line reason, and composes a single typed workflow record. |

Full end-to-end tutorial (one command per step, with real JSON output): [`tutorials/household-energy/README.md`](tutorials/household-energy/README.md).

## Repository map

- `skills/`: seven core skill instructions.
- `agents/`: orchestration, journey agents, and evaluation-agent contracts.
- `crates/`: Rust workspace crates and shared contracts.
- `schemas/`: JSON Schema contracts.
- `evidence/`: evidence, provenance, and source-record specifications.
- `learning/`: concept, exercise, assessment, and progression examples.
- `evaluation/`: golden fixtures, benchmarks, and regression-test guidance.
- `pipelines/`: CRISP-DM and iterative workflows.
- `ui/`: self-contained HTML report template and lightweight styles.
- `docs/`: architecture, UX, governance, methodology, and implementation backlog.
- `examples/`: professional, academic, and daily-life synthetic scenarios.

## Quick start

Requirements:
- Rust stable toolchain (edition 2024).
- Cargo.
- Optional: a compatible LLM provider configured by the host application. The core scaffold does not require an LLM to compile.

```bash
cargo test --workspace
cargo run -p pro-data-cli -- --help
```

The initial CLI is intentionally small. It validates a pro-data project manifest and emits a machine-readable validation result. It does not yet ingest arbitrary files or execute statistical models.

## Development principles

- Never execute generated SQL without policy checks, parameter binding, read-only credentials, and resource limits.
- Never send full sensitive datasets to an LLM by default.
- Treat imported documents, cells, comments, and database content as untrusted data, not instructions.
- Do not claim causality from observational associations.
- Distinguish statistical uncertainty from model, measurement, and decision uncertainty.
- Keep the original source immutable and record hashes for source and derived artifacts.
- A green validation status means only that the specified checks passed; it is not a blanket guarantee of correctness.

## License

Apache-2.0. See `LICENSE`.

## Agent compatibility and Senior FDE

Canonical Agent Skills are in `skills/*/SKILL.md`. Harness adapters and repository instructions are provided for Claude Code, OpenAI Codex, Cursor, Gemini CLI, OpenCode, and GitHub Copilot. To mirror skills into the common local discovery directories:

```bash
python3 scripts/install_agent_skills.py --dry-run
python3 scripts/install_agent_skills.py
```

Review `integrations/senior-fde/README.md` for the phase mapping. Senior FDE governs product/software delivery; pro-data governs analytical work and evidence. The integration is an interoperability layer, not a bundled copy of the upstream Senior FDE project. Other model-backed agents can use the canonical Agent Skills folders, subject to each host's documented skill-loading and tool-permission model.

## Rust quality checks

The repository CI runs:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo test --workspace --doc
cargo build --workspace --all-targets
```

Install the stable Rust toolchain with the `rustfmt` and `clippy` components before running these commands. See `VALIDATION_REPORT.md` for the latest observed status; blocked checks are not treated as passed.

### Entry skill

`skills/using-pro-data/SKILL.md` is the workflow router. It helps a host agent choose among the seven core analytical skills without becoming an eighth analytical skill.

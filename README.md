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

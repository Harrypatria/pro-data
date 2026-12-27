# senior-data validation report

**Validation date:** 2026-12-27  
**Repository state:** development scaffold with cross-agent adapters and implementation handoff prompt  
**Overall status:** repository-level checks passed; Rust toolchain checks blocked; not production-ready.

## Rust toolchain checks — blocked

The environment has no `rustc`, `cargo`, `rustup`, Docker, or Podman executable. A request to `https://static.rust-lang.org` failed with DNS resolution error (`Could not resolve host: static.rust-lang.org`), so installing the toolchain in this session was not possible.

| Command | Exit code | Result |
|---|---:|---|
| `rustc --version` | 127 | Blocked: `rustc: command not found` |
| `cargo --version` | 127 | Blocked: `cargo: command not found` |
| `cargo fmt --all -- --check` | 127 | Blocked: Cargo unavailable |
| `cargo clippy --workspace --all-targets -- -D warnings` | 127 | Blocked: Cargo unavailable |
| `cargo test --workspace --all-targets` | 127 | Blocked: Cargo unavailable; Rust unit and integration tests not executed |
| `cargo test --workspace --doc` | 127 | Blocked: Cargo unavailable; doctests not executed |
| `cargo build --workspace --all-targets` | 127 | Blocked: Cargo unavailable; compilation not executed |

These are not passing checks. The Rust code, including Rust integration tests, remains unverified by a compiler in this environment. Run the commands above in CI or a provisioned Rust stable environment before treating the Rust workspace as validated.

## Executed repository checks

| Check | Result | Evidence |
|---|---|---|
| `python3 scripts/validate_repo.py` | Passed | 7 checks, 0 failures; JSON parsing, schema references, Markdown links, skill inventory, Rust crate inventory, dependency declaration, conflict-marker scan |
| `python3 -m unittest discover -s tests -v` | Passed | 3 installer tests passed |
| `python3 scripts/install_agent_skills.py --dry-run` | Passed | Enumerated 8 canonical skills across 6 host targets without writing files |
| Installer smoke install to `/tmp/senior-data-agent-install-smoke` | Passed | Skill mirrors created by installer; isolated outside repository |
| Plugin manifest JSON parsing | Passed | Claude, Codex, Cursor, and Gemini manifests parsed |
| Plugin skill path resolution | Passed | All three plugin skill paths resolve to repository `skills/` directory |

## Added interoperability assets

- `.claude-plugin/plugin.json`
- `.codex-plugin/plugin.json`
- `.cursor-plugin/plugin.json`
- `gemini-extension.json`
- `AGENTS.md`, `GEMINI.md`, `.github/copilot-instructions.md`
- `.opencode/README.md`
- `integrations/senior-fde/README.md`
- `integrations/senior-fde/COMPATIBILITY.md`
- `scripts/install_agent_skills.py`
- `tests/test_installer.py`
- `skills/using-senior-data/SKILL.md`

The adapters provide repository instructions, portable skill files, and manifest entry points. They do not automatically provide model API credentials, MCP tools, database access, or identical runtime behavior across agent products. Verify each host's current plugin/skill conventions before installation.

## Senior FDE boundary

The integration maps Senior FDE's software-delivery lifecycle (discovery through handoff) to senior-data's analytical lifecycle. senior-data does not bundle, install, or claim ownership of the upstream Senior FDE skills. Use the upstream project and license directly when adopting it: https://github.com/Harrypatria/senior-fde .

## Remaining work

1. Run Rust formatting, Clippy, unit/integration/doc tests, and build in a provisioned environment.
2. Implement and test the complete CSV ingestion → profiling → repair preview/approval → analysis → validation → evidence-linked HTML report workflow.
3. Validate plugin installation and skill triggering against actual supported versions of each host, not just JSON parsing and file mirroring.
4. Implement provider/MCP adapters only where a concrete provider and permission model are selected.
5. Complete the production security, privacy, performance, and statistical review.

## Release note

The ZIP should be treated as a development handoff snapshot, not a production release. A passing Python/static check does not imply Rust compilation, statistical correctness, security certification, or complete connector support.

## 0.2.0 install verification — 2026-12-27

Post-rename runtime verification for `senior-data@0.2.0` (commit `6ad91c5`).

| Check | Command | Result |
|---|---|---|
| Rust workspace build | `cargo check --workspace` | **pass** — all four renamed crates compile |
| Rust tests | `cargo test --workspace` | **pass** — 5/5 unit tests, 0 failures |
| Installer tests | `python tests/test_installer.py` | **pass** — 3/3 |
| Repo validator | `python scripts/validate_repo.py` | **pass** — 7/7 checks |
| npm publish | `npm publish` → `npm view senior-data version` | **pass** — `0.2.0` live since 2026-12-27 20:13 UTC |
| npx install | `npx senior-data@0.2.0 install` | **pass** — `Installed 54 skill directory copies across 6 host(s)` (9 skills × 6 hosts) |
| Old scoped package | `npm view @harrypatria/pro-data` | **unpublished** at 2026-12-27 20:19 UTC |

**Skills registered (9):** `senior-data-ingest`, `senior-data-profile`, `senior-data-explore`, `senior-data-test`, `senior-data-model`, `senior-data-explain`, `senior-data-verify`, `senior-data-insights-ui`, `using-senior-data`.

**README badges (HTTP 200, live content):** CI `passing` · npm `v0.2.0` · stars `2` · last commit `today` · license `Apache-2.0`. The earlier `repo not found` shown on the stars badge was a shields.io cache from the GitHub repo-rename redirect; fresh fetches now return the real count.

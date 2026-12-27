<p align="center">
  <a href="https://github.com/Harrypatria/senior-data">
    <img src="assets/hero-banner.svg" width="100%" alt="Senior Data: From raw data to defensible decisions" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/Harrypatria/senior-data/actions"><img src="https://img.shields.io/github/actions/workflow/status/Harrypatria/senior-data/ci.yml?branch=main&style=flat-square&label=CI&color=1D4ED8" alt="CI" /></a>
  <a href="https://www.npmjs.com/package/senior-data"><img src="https://img.shields.io/npm/dm/senior-data?style=flat-square&label=npm%20downloads&color=1D4ED8" alt="npm downloads" /></a>
  <a href="https://github.com/Harrypatria/senior-data/stargazers"><img src="https://img.shields.io/github/stars/Harrypatria/senior-data?style=flat-square&label=stars&color=1D4ED8" alt="GitHub stars" /></a>
  <a href="https://github.com/Harrypatria/senior-data/network/members"><img src="https://img.shields.io/github/forks/Harrypatria/senior-data?style=flat-square&label=forks&color=27272A" alt="GitHub forks" /></a>
  <a href="https://www.npmjs.com/package/senior-data"><img src="https://img.shields.io/npm/v/senior-data?style=flat-square&label=npm&color=27272A" alt="npm version" /></a>
  <a href="https://github.com/Harrypatria/senior-data/commits/main"><img src="https://img.shields.io/github/last-commit/Harrypatria/senior-data?style=flat-square&label=last%20commit&color=27272A" alt="Last commit" /></a>
</p>

<p align="center">
  <code>npx senior-data install</code> ·
  <a href="https://github.com/Harrypatria/senior-data/stargazers">Star</a> ·
  <a href="https://github.com/Harrypatria/senior-data/fork">Fork</a> ·
  <a href="https://github.com/Harrypatria/senior-data/issues">Contribute</a> ·
  <strong>Apache-2.0</strong>
</p>

> Development scaffold (`P0-P2`). Not independently certified for production yet.

---

<p align="center">
  <img src="assets/data-to-insight.svg" width="100%" alt="From Raw Data to Defensible Insight" />
</p>

<p align="center">
  <img src="assets/repo-timeline-scurve.svg" width="100%" alt="Pipeline Chronicle" />
</p>

<p align="center">
  <img src="assets/repo-periodic-table.svg" width="100%" alt="Periodic Table of Senior Data" />
</p>

<p align="center">
  <img src="assets/impact-sankey.svg" width="100%" alt="Invariants Ledger Sankey" />
</p>

<p align="center">
  <img src="assets/leadership-radial.svg" width="100%" alt="Showcases and Harnesses Radial" />
</p>

---

## Without vs. with `/senior-data`

Captured CLI output on [`meter.csv`](tutorials/household-energy/data/meter.csv) ([outputs](tutorials/household-energy/outputs/)).

| Skill | Without | With `/senior-data` |
| :--- | :--- | :--- |
| [`ingest`](tutorials/without-vs-with/senior-data-ingest.md) | "Loaded 10 rows." | SHA-256 `source_id`, UTF-8 check, 50 MiB guard. |
| [`profile`](tutorials/without-vs-with/senior-data-profile.md) | "Looks clean." | `dup: 1`, `null: 1`, rejects `meter_id`, flags `9999.9`. |
| [`explore`](tutorials/without-vs-with/senior-data-explore.md) | "M-006 uses 9999.9 kWh." | Blocks sentinel error from leaving pipeline. |
| [`test`](tutorials/without-vs-with/senior-data-test.md) | "Mean: 1254.5 kWh." | `warning`: sd 3280 &gt;&gt; 1254, IQR outlier stamped. |
| [`model`](tutorials/without-vs-with/senior-data-model.md) | "p=0.03. Switch tariffs." | `AnalysisPlan` held (`proposed`, approval required). |
| [`explain`](tutorials/without-vs-with/senior-data-explain.md) | "Move standard users." | Cites verified cells only; withholds tariff claim. |
| [`verify`](tutorials/without-vs-with/senior-data-verify.md) | "Ready?" -&gt; "Yes." | Returns `blocked` until `9999.9` is confirmed. |
| [`using-senior-data`](tutorials/without-vs-with/using-senior-data.md) | Ad-hoc tool pick. | Typed route in exact skill order. |
| [`insights-ui`](integrations/ui-medic/README.md) | Rebuilt chart, lost CI. | Static shadcn page via ui-medic; refuses uncited cards. |

---

<p align="center">
  <img src="assets/claude-journey.svg" width="100%" alt="Claude AI /senior-data Without vs With Comparison" />
</p>

<p align="center">
  <img src="assets/agentic-pipeline.svg" width="100%" alt="Agentic Pipeline" />
</p>

---

## Governance &amp; readiness

<p align="center">
  <img src="assets/wef-2032-alignment.svg" width="100%" alt="Evidence and Integrity Map" />
</p>

<p align="center">
  <img src="assets/research-timeline.svg" width="100%" alt="Capability and CI Cadence" />
</p>

<p align="center">
  <img src="assets/research-matrix.svg" width="100%" alt="Determinism and Actionability Matrix" />
</p>

<p align="center">
  <img src="assets/research-longitudinal.svg" width="100%" alt="Readiness Matrix by Phase" />
</p>

---

## Install

```bash
npx senior-data@0.2.0 install              # all 6 hosts
npx senior-data@0.2.0 install --host claude --target .
npx senior-data@0.2.0 install --dry-run
```

`Rust 2024` · `Cargo` · `JSON Schema` · `Node ESM` · `Python 3` · `Apache-2.0`

---

<details>
  <summary><strong>Principles &amp; phases</strong></summary>

1. Frame before method.
2. Source data stays immutable.
3. Code computes; LLMs explain.
4. Every claim links to evidence.
5. Validation is a gate.
6. Teach while delivering.
7. Local, read-only, least privilege.
8. Backtrack with approval.

**P0:** Frame, Method, Repair, Review · **P1:** Guide, Context, Decide, Deliver · **P2:** Coach, Source, Benchmark.

</details>

<details>
  <summary><strong>Repo &amp; Rust CI</strong></summary>

`skills/` · `agents/` · `crates/` · `schemas/` · `evidence/` · `pipelines/` · `tutorials/` · `docs/` · `ui/`

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

</details>

<details>
  <summary><strong>Harnesses &amp; integrations</strong></summary>

Hosts: Claude Code · Codex · Cursor · Gemini CLI · OpenCode · GitHub Copilot.

```bash
python3 scripts/install_agent_skills.py
```

[`integrations/senior-fde/`](integrations/senior-fde/README.md) couples delivery to evidence. [`integrations/ui-medic/`](integrations/ui-medic/README.md) ships verified findings as a static shadcn page.

Licensed under **Apache-2.0**.

</details>

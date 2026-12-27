---
name: senior-data-verify
description: Run mandatory deterministic validation and create reproducibility records.
---

# Verify

Run mandatory deterministic validation and create reproducibility records.

## When to use
Every stage that produces data, calculations, findings, or reports must invoke applicable checks.

## Workflow
1. Load the validation plan and applicable rules.
2. Execute deterministic checks using trusted code, not an LLM self-attestation.
3. Record passed, warning, blocked, and not-applicable checks separately.
4. Block only the affected operation when a critical rule fails; permit safe descriptive work where justified.
5. Verify evidence references, lineage, units, denominators, and report consistency.
6. Record software, skill, configuration, input and artifact fingerprints.
7. Produce a signed or integrity-protected manifest when signing infrastructure exists.

## Guardrails
- Never convert an unrun check into a pass.
- A passed check is scoped to that check and does not prove overall correctness.
- Do not suppress warnings or overwrite audit records.
- Keep validation rules versioned and testable.
- Require human approval for policy-defined consequential actions.

## Outputs
Validation report, audit events, provenance references, reproducibility manifest, and explicit residual risks.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

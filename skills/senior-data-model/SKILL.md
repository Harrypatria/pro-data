---
name: senior-data-model
description: Build and evaluate introductory predictive or explanatory models.
---

# Model

Build and evaluate introductory predictive or explanatory models.

## When to use
The user has a defined prediction or explanation objective and adequate data.

## Workflow
1. Define target, prediction time, unit of prediction, and intended use.
2. Establish a simple baseline before a more complex model.
3. Split data according to the real deployment setting; use time-aware splits when needed.
4. Fit preprocessing only on training data.
5. Check leakage, imbalance, missingness, and relevant subgroup performance.
6. Evaluate with metrics appropriate to the target and decision context.
7. Compare calibration, errors, robustness, and baseline performance.
8. Document intended-use boundaries and monitoring needs.

## Guardrails
- No claim of production readiness from a single offline score.
- No random split where it leaks time, people, entities, or repeated observations.
- No target leakage through post-outcome variables.
- Do not rank people or make high-impact decisions without appropriate governance and human review.
- Show uncertainty and limitations; do not overstate generalisation.

## Outputs
Model card, data split record, baseline comparison, metrics, diagnostics, and reproducibility manifest.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

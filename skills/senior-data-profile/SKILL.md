---
name: senior-data-profile
description: Assess structure, completeness, consistency, and data suitability.
---

# Profile

Assess structure, completeness, consistency, and data suitability.

## When to use
A dataset has been registered and needs a quality and structure assessment.

## Workflow
1. Summarise rows, columns, types, candidate keys, and grain.
2. Measure missingness by column and relevant groups.
3. Inspect duplicates, invalid values, inconsistent categories, ranges, and date coverage.
4. Distinguish observed facts from inferred semantic meaning.
5. Check join-key uniqueness and referential integrity when related tables exist.
6. Identify possible leakage or target contamination only when a modelling target is known.
7. Produce issue-level evidence and remediation options.

## Guardrails
- Do not apply universal missingness or outlier thresholds.
- Do not delete, impute, or recode data during profiling.
- Do not label a value an outlier solely because it is rare.
- Distinguish dataset-level quality from fitness for a specific question.
- Report checks not run.

## Outputs
Profile report, schema, quality metrics, issue register, and recommended next actions.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

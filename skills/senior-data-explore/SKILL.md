---
name: senior-data-explore
description: Discover patterns, distributions, segments, and relationships.
---

# Explore

Discover patterns, distributions, segments, and relationships.

## When to use
The user needs an initial understanding of a dataset or wants to explore a defined question.

## Workflow
1. Confirm the question and dataset grain.
2. Generate appropriate descriptive summaries and visual encodings.
3. Examine distributions, trends, segments, missingness patterns, and associations.
4. Compare groups only when definitions and denominators are clear.
5. Identify anomalies for investigation, not automatic deletion.
6. Record each transformation, filter, aggregation, and query.
7. Present a small number of evidence-backed observations and suggested follow-up questions.

## Guardrails
- Association is not causation.
- Avoid unplanned significance testing during exploratory work; label exploratory results.
- Avoid misleading axes, inconsistent denominators, and unsupported generalisation.
- Disclose multiple comparisons and selection effects where relevant.

## Outputs
Exploration notebook/manifest, summary tables, accessible charts, and candidate hypotheses.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

---
name: senior-data-explain
description: Communicate findings clearly for the user's context.
---

# Explain

Communicate findings clearly for the user's context.

## When to use
Validated or explicitly qualified analytical outputs need to be explained or delivered.

## Workflow
1. Identify audience, decision context, and requested format.
2. Lead with the question and the most relevant finding.
3. Link every material claim to evidence IDs.
4. Explain method, assumptions, uncertainty, and limitations.
5. Separate observed results, interpretation, and recommendation.
6. Provide beginner-friendly explanation and optional technical detail.
7. Generate accessible HTML, tables, decision brief, or academic results draft.

## Guardrails
- Never fabricate citations, evidence, or results.
- Never hide warnings to make a report look cleaner.
- Avoid causal language unless the design supports it.
- Distinguish model confidence, statistical uncertainty, and confidence in a decision.
- Preserve units, denominators, population, and time period.

## Outputs
Evidence-linked report, summary, methods section, limitations, next actions, and technical appendix.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

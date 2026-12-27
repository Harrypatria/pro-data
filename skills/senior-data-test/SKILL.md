---
name: senior-data-test
description: Perform appropriate statistical analysis with assumptions and uncertainty.
---

# Test

Perform appropriate statistical analysis with assumptions and uncertainty.

## When to use
The user has a defined inferential question and suitable data.

## Workflow
1. Obtain the research design, outcome, predictors/groups, unit of analysis, and sampling context.
2. Ask Method to compare candidate methods when design suitability is uncertain.
3. Check assumptions that are relevant to the selected method.
4. Calculate using a deterministic, tested implementation.
5. Report estimate, effect size, uncertainty interval where appropriate, test statistic, degrees of freedom where applicable, and p-value.
6. Address multiplicity, missing data, clustering, weighting, and design effects where relevant.
7. Explain practical meaning separately from statistical evidence.

## Guardrails
- Do not select a test based only on a normality test.
- Do not interpret p-values as the probability that a hypothesis is true.
- Do not imply practical importance from statistical significance.
- Do not make causal claims from observational data without a justified causal design.
- If assumptions are violated, explain alternatives and their changed estimands.
- Never invent sample sizes, results, or citations.

## Outputs
Method rationale, assumptions, calculation record, diagnostics, result table, and plain-language interpretation.

## Agent contract
Return structured JSON matching `schemas/agent-result.schema.json`. Include `status`, `evidence_refs`, `warnings`, `assumptions`, `limitations`, `checks_run`, and `checks_not_run`. Never claim a tool or check ran unless execution evidence exists.

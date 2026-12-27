# senior-data-verify — without vs. with

**Task:** Decide whether the report is ready to send to the operations team.

## Without the skill

```
> Ready to send?
Yes, the analysis is complete.
```

What was actually verified: nothing specific. The reviewer has no checklist, so the answer is a vibe.

## With `senior-data-verify`

Produces a verification record that enumerates every acceptance criterion from the plan and labels each one `passed`, `warning`, `blocked`, or `not_run`. A green overall status requires every criterion to be `passed` *and* every assumption in the plan to be confirmed.

For the household-energy run:

| Criterion (from plan.success_criteria + plan.assumptions_to_confirm) | Status | Evidence |
|---|---|---|
| p<0.05 and CI excludes zero for tariff effect | `not_run` | `senior-data check` returned `overall_status: "warning"` upstream; tariff test never executed |
| 9999.9 is a sentinel for meter fault, not real demand | `blocked` | Assumption still unconfirmed; `outputs/05-plan.json.assumptions_to_confirm` lists it |

Overall status: **blocked**. `senior-data-verify` refuses to mark the report ready. A "yes" answer from the without-skill case would have shipped a wrong recommendation.

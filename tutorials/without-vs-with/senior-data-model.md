# senior-data-model — without vs. with

**Task:** Pick a method to answer "Does tariff explain variation in January kWh?"

## Without the skill

```
> Fit a regression on tariff and reading_kwh.
I ran a linear regression. Coefficient 48.2 (p=0.03). Economy7 uses more.
```

Issues: no stated assumptions, no mention that one value is a 9999.9 sentinel, no CI, no fallback if normality fails, no acknowledgement that n=9. A reader cannot tell whether to trust it.

## With `senior-data-model`

Produces an `AnalysisPlan` with explicit `method_rationale`, `assumptions_to_confirm`, `success_criteria`, and `limitations`. The plan is `approval_required: true` and `status: "proposed"` — nothing runs until the user accepts it.

Actual plan output (abridged from `outputs/05-plan.json`):

```json
{
  "objective": "Estimate January kWh per household and segment by tariff",
  "method_rationale": "Group means and 95% CI on cleaned data; non-parametric follow-up if normality fails",
  "success_criteria": ["p<0.05 and CI excludes zero for tariff effect"],
  "assumptions_to_confirm": ["9999.9 is a sentinel for meter fault, not real demand"],
  "limitations": ["Observational cross-section; no causal claim about tariff choice"],
  "approval_required": true,
  "status": "proposed"
}
```

The disagreement about 9999.9 is now a documented assumption that blocks the pipeline until resolved, not a silent bias inside a coefficient.

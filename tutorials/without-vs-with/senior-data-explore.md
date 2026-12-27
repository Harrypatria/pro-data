# senior-data-explore — without vs. with

**Task:** Find the first interesting pattern in the meter data.

## Without the skill

```
> Anything interesting here?
There's a meter M-006 using 9999.9 kWh — that household uses a lot of power.
Also, tariff splits roughly 50/50.
```

What went wrong: the model took `9999.9` at face value as a real reading. A classic data entry sentinel got reported as a finding. A reviewer would catch it; an automated downstream step would not.

## With `senior-data-explore`

Exploration is bounded by what the profile already said. Before claiming a pattern:

- ask what the profile flags (extreme `max`, duplicate row, missing value),
- require a confirmed hypothesis per claim,
- disallow comparisons that depend on values the profile marked as suspect.

Draft finding, with `senior-data-explore` gating the reasoning:

> `reading_kwh` ranges from 67.2 to 9999.9, but the profile flags `max=9999.9` as a candidate sentinel and the sample has one missing value and a duplicate row. Before any claim about household consumption, the pipeline must either confirm 9999.9 is a real reading (unlikely — it is the standard meter-fault code) or exclude it. Grouped means on the raw data would be misleading; see `senior-data-test` for the deterministic check that will catch this.

The output is deliberately cautious. The skill does not produce a cleaner answer; it blocks a confident wrong one.

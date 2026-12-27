# senior-data-explain — without vs. with

**Task:** Write the one-paragraph finding for a non-technical reader.

## Without the skill

> **Finding:** Economy7 households use significantly more electricity. We recommend moving standard-tariff households to economy7 to reduce their costs.

A reasonable-sounding sentence that does not survive the data. There are only ten rows, one is blank, one is duplicated, one is a sentinel, no cleaning was done, and the recommendation does not follow from the (missing) analysis.

## With `senior-data-explain`

Explanation is built from, and cannot exceed, what the plan + checks produced.

> **Finding (draft, requires review):** On the uncleaned January sample of 10 meter readings, 9 were numeric and one blank. A single value (9999.9 on M-006) is almost certainly a meter-fault sentinel and remains unresolved; it alone shifts the mean from ~140 to ~1255 kWh. No tariff claim is made because the deterministic check returned `overall_status: "warning"` for `reading_kwh` and the plan's assumption "9999.9 is a sentinel for meter fault" is still unconfirmed. Next step: confirm the sentinel, rerun the check on the cleaned sample, then re-evaluate the tariff hypothesis.

Nothing is overclaimed. Every number in the paragraph traces back to a profile cell or a check outcome.

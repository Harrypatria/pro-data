# senior-data-profile — without vs. with

**Task:** Describe the shape and quality of `meter.csv`.

## Without the skill

```
> How does the data look?
Looks good — 10 readings, two tariff types, numbers and dates.
```

Missing: the one blank `reading_kwh`, the duplicate `M-001` row, the 9999.9 that will skew every average, whether `meter_id` is actually a key.

## With `senior-data-profile`

Actual output of `senior-data profile --path .../meter.csv` (see `outputs/02-profile.json`):

- `"rows": 10`, `"columns": 4`
- `"duplicate_rows": 1` — the M-001 repeat is counted, not ignored
- `"candidate_id_columns": []` — `meter_id` is rejected as an ID because of that duplicate
- `reading_kwh`: `"inferred_type": "float"`, `"missing": 1`, numeric block shows `min: 67.2`, `max: 9999.9`, `mean: 1254.52` — the extreme `max` is surfaced, not hidden inside an average
- `read_at`: `"inferred_type": "date"` (ISO-8601 detected without a schema)
- `tariff`: `"inferred_type": "string"`, `"distinct": 2`

Every downstream decision (keep the duplicate? treat 9999.9 as real?) now has evidence attached.

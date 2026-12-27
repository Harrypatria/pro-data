# senior-data + ui-medic-skill

Mirrors the pattern of `integrations/senior-fde/`. Upstream: https://github.com/Harrypatria/ui-medic-skill (review its license before vendoring).

## Responsibilities

- **ui-medic-skill**: component primitives, accessibility rules, light/dark parity, responsive breakpoints. It does not interpret data.
- **senior-data**: evidence contracts, refusal rules, numeric values with units. It does not style.

The `senior-data-insights-ui` skill in this repo is the seam. It consumes a `senior-data-explain` artifact and emits a static HTML page using ui-medic primitives.

## Data contract (input to insights-ui)

```json
{
  "artifact_id": "...",
  "cards": [
    {
      "id": "card-tariff-effect",
      "title": "Economy7 households use more kWh",
      "value": "+71.2 kWh",
      "ci": "[31.0, 111.4]",
      "status": "verified",
      "evidence_ref": ["EV-023"]
    }
  ]
}
```

A card with no `evidence_ref` or an ID that does not resolve under `evidence/` is refused at render. The output HTML never carries a number that was not in the input.

## Output guarantees

- One static HTML file plus `tokens.css`. No JS fetch calls at runtime.
- Dark and light themes render identical values.
- WCAG AA contrast on both themes.
- Prints cleanly at A4 and letter.

## Not covered

- Data acquisition, transformation, or model inference. Use the main `senior-data` skills for those.
- Live dashboards. This integration ships static artifacts only.

## Recommended prompt

> Use `senior-data-explain` to produce the verified artifact. Then call `senior-data-insights-ui` with ui-medic primitives to render it as a static page. Do not re-open the data.

---
name: senior-data-insights-ui
description: Render verified findings from senior-data outputs as a static, responsive shadcn-style UI. Runs after senior-data-explain emits an artifact citing evidence IDs. Does not fetch, transform, or reinterpret data.
version: 0.1.0
---

# senior-data-insights-ui

## When to use
- A finished `senior-data-explain` artifact exists with cited `evidence_ref` IDs.
- Stakeholder wants a shareable page, not another run of the pipeline.

## When not to use
- No approved analysis plan (`approval_required: true` still pending).
- Any claim lacks a matching entry in `evidence/`.
- Data is sensitive and the host target is public.

## Contract
- Input: one JSON artifact from `senior-data-explain`.
- Output: one static HTML file plus tokens.css. No network calls at runtime.
- The renderer refuses to emit a card whose `evidence_ref` does not resolve against the project's `evidence/` manifest.

## Integration with ui-medic
See `integrations/ui-medic/README.md`. ui-medic supplies the component primitives and accessibility rules; senior-data-insights-ui supplies the data contract and the refusal-to-render rule.

## Stops
- Missing evidence entry: emit `blocked`, name the missing ID.
- Mixed units or missing CI: render the value with a warning badge; do not hide it.
- Dark/light parity: both themes must render the same values.

## Files
- `references/schema.json`: input contract.
- `references/template.html`: static shell. Edit only through the skill.

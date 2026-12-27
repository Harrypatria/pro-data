# Implementation backlog and acceptance criteria

## P0 — Trustworthy analytical workflow
1. Frame agent and plan schema.
   - Given an ambiguous request, produce objective, question, success criteria, assumptions, and proposed steps.
   - Plan remains proposed until user approval.
2. Method agent.
   - Compare at least two viable methods where meaningful.
   - State assumptions, estimand, data requirements, and limitations.
3. Repair workflow.
   - Preview affected rows and before/after values.
   - No source overwrite.
   - Material changes require approval.
4. Review agent.
   - Every material claim is checked against evidence references.
   - Unsupported causal language is flagged.
5. Validation service.
   - Unrun checks cannot pass.
   - Blocked checks prevent the affected operation.
6. Evidence registry.
   - Stable evidence IDs and source/method references.

## P1 — End-to-end value
1. Guide and Context agents.
2. Project memory with user inspection and deletion.
3. Provenance graph and lineage viewer.
4. Decide agent and decision records.
5. Deliver agent and accessible HTML report.
6. Project version history and reproducible handover.

## P2 — Defensibility
1. Coach and user-controlled learning profile.
2. Source agent with citation provenance.
3. Golden datasets and benchmark harness.
4. Domain benchmark packs.
5. Regression suite and quality dashboard.

## Release gates
- No critical security finding.
- Statistical implementations pass independent reference tests.
- All report claims have evidence or are clearly labelled as interpretation.
- No unrun check is represented as passed.
- User can inspect and reverse transformations.
- Beginner users can complete representative tasks without specialist terminology.
- Intermediate users can inspect methods, parameters, SQL, and provenance.

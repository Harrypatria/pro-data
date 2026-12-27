# Orchestration

The orchestrator is a policy-controlled workflow coordinator, not an unconstrained agent swarm.

## Components
- `router`: maps intent to a minimal set of capabilities.
- `planner`: creates an editable plan and stage dependencies.
- `context`: retrieves approved project context and resolves conflicts.
- `execution`: schedules bounded tools and deterministic Rust services.

## Routing rules
1. Frame unclear or consequential objectives before analysis.
2. Ingest and Profile before transformations or modelling.
3. Method precedes Test/Model when suitability is not already established.
4. Repair proposes changes; user approval is required for material/lossy changes.
5. Review challenges substantive conclusions.
6. Verify executes applicable deterministic checks at every stage.
7. Explain and Deliver operate only on registered evidence and disclose gaps.
8. Coach is opt-in or contextually offered, never forced.
9. Source is used only when external evidence is relevant and retrieval is available.
10. Benchmark runs in development/evaluation pipelines, not as a substitute for runtime validation.

## State machine
`proposed -> approved -> executing -> validating -> completed`

Additional terminal or review states: `blocked`, `failed`, `cancelled`, `needs_review`.

Transitions must be persisted. A blocked stage cannot silently transition to completed. Backtracking creates a new stage attempt and preserves prior artifacts.

## Minimal routing examples
- Messy workbook: Ingest -> Profile -> Repair (preview) -> approval -> Verify.
- Research comparison: Frame -> Context -> Ingest -> Profile -> Method -> approval -> Test -> Review -> Verify -> Explain.
- Forecast request: Frame -> Profile -> Method -> Model -> Review -> Verify -> Decide/Deliver.
- Learn statistics: Guide -> Coach -> task-specific Test/Explore -> optional practice.

## Concurrency
Run independent read-only checks concurrently only when their inputs are immutable. Serialize writes to project state and transformations. Set time, memory, row, query, and token budgets.

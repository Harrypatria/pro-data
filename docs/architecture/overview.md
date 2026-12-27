# Architecture overview

## Separation of responsibilities
- LLM agents: senior-data intent, plan, explain, compare, and coordinate.
- Rust services: parse, transform, calculate, validate, hash, and persist.
- UI: show plan, evidence, warnings, learning, and outputs.
- Connectors: expose scoped, permissioned access to external sources.

## Four layers
1. User experience.
2. Orchestration and workflow state.
3. Core skills and journey agents.
4. Deterministic execution and trust infrastructure.

## Design constraints
- Avoid unrestricted agent-to-agent messaging.
- Use typed contracts and stable IDs.
- Persist state transitions.
- Set budgets for time, memory, rows, SQL, and model tokens.
- Keep connectors optional and least-privilege.
- Do not require a multi-agent framework for simple tasks.

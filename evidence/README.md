# Evidence system

Evidence is the shared handoff mechanism between agents. Store claims, calculations, source records, and validation artifacts as distinct entities.

## Minimum evidence record
- Stable evidence ID.
- Project and task IDs.
- Source and dataset version IDs.
- Query/transformation/method ID.
- Parameters and execution environment.
- Result payload or artifact reference.
- Validation references.
- Created-at timestamp and actor.
- Sensitivity and retention labels.

Never store secrets or unnecessary raw personal data in evidence records.

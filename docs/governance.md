# Governance and safety

## Data protection
- Data minimisation and purpose limitation.
- Explicit project access controls.
- Configurable retention and deletion.
- Redaction of credentials and connection strings in logs.
- Sensitive-data detection before external model calls.
- Local processing by default where feasible.

## Security
- Read-only database access by default.
- Parameterised SQL and allowlisted operations.
- Query timeouts, row limits, memory limits, and cancellation.
- File size and parser limits.
- Treat prompt injection in data/document content as untrusted input.
- Keep secrets in an OS secret store or managed secret service.

## Human oversight
Require approval for lossy transformations, external publication, destructive operations, sensitive-data transfer, and consequential decisions.

## Audit
Record actor, action, timestamp, project, tool, parameters (redacted), outcome, and artifact references. Protect logs against silent modification.

## Validation
Report passed, warning, blocked, and not-applicable. Also report checks not run. Never let an LLM self-certify validation.

## Responsible AI
Avoid sensitive inference, discriminatory profiling, unsupported causal claims, and high-impact automated decisions. Provide a route for human review and correction.

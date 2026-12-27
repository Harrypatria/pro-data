# Architecture decision log

## ADR-001: Rust-first deterministic engine
Decision: use Rust for core execution, data handling, validation, and packaging.
Reason: memory safety, performance, typed contracts, and portable deployment.
Trade-off: integrate specialised tools where the Rust ecosystem lacks mature validated coverage.

## ADR-002: Skills separate from execution crates
Decision: portable `SKILL.md` instructions do not implement calculations.
Reason: portability and independent testing.

## ADR-003: Evidence registry as shared handoff
Decision: agents exchange stable evidence references rather than free-form claims.
Reason: traceability and reduced duplication.

## ADR-004: Human approval for material side effects
Decision: repair previews, external publication, destructive changes, and consequential actions require approval.
Reason: user agency and safety.

## ADR-005: Beginner and intermediate modes
Decision: plain-language defaults with optional technical detail.
Reason: accessibility without limiting capable users.

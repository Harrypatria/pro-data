# Agent inventory

## Core skills (7)
Ingest, Profile, Explore, Test, Model, Explain, Verify.

## Journey agents (10)
Frame, Context, Guide, Repair, Method, Review, Decide, Source, Coach, Deliver.

## Evaluation agents (3)
Benchmark, Quality, Feedback.

## Orchestration components (4)
Router, Planner, Context Manager, Execution Manager.

Not every role requires a separate LLM process. Prefer deterministic functions for schema checks, validation, hashing, state transitions, and metric calculations. Use LLM reasoning only where language understanding, synthesis, or explanation adds value.

## Entry point

`skills/using-senior-data/SKILL.md` is the routing skill. It is not an additional core analytical capability; it selects the relevant core skills and journey agents.

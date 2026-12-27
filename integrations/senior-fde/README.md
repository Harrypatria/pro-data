# senior-data + Senior FDE interoperability

This integration aligns senior-data's analytical workflow with the public Senior FDE methodology without copying or claiming ownership of its skills. Upstream reference: https://github.com/Harrypatria/senior-fde (MIT-licensed; review its current files and license before vendoring or modifying anything).

## Complementary responsibilities

- **Senior FDE** governs delivery of a software solution: discovery, recon, BRD, SRD, UML, wave plan, spec gate, MVP, runtime verification, and handoff.
- **senior-data** governs the analytical work inside that solution: question framing, data ingestion, profiling, exploration, method selection, analysis, explanation, evidence provenance, and validation.

Use Senior FDE to specify and govern the product/application. Use senior-data to make the data and research outputs defensible. Neither framework replaces the other's gate.

## Stage mapping

| Senior FDE phase | senior-data contribution | Handoff artifact |
|---|---|---|
| Discover | `frame`, `context` | `docs/DISCOVERY.md` + analytical question and decision context |
| Recon | `source`, `ingest`, `profile` | source inventory, schema/profile, data access constraints |
| BRD | `frame`, `decide` | business requirements linked to analytical outcomes |
| SRD | `method`, `review` | data contracts, method requirements, validation controls |
| UML | orchestration contracts | data-flow and evidence-provenance diagrams |
| Plan | analysis plan | approved pipeline, acceptance criteria, assumptions |
| Spec gate / MVP | deterministic senior-data CLI and skills | analysis implementation only after requirements and approval |
| Verify | `test`, `verify`, `benchmark`, `quality` | validation report, test evidence, provenance manifest |
| Handoff | `explain`, `deliver`, `coach` | HTML report, limitations, reproducibility instructions |
| Skill eval | senior-data skill trigger and workflow tests | regression evaluation report |

## Shared invariants

1. No production implementation before requirements and technical design are approved.
2. No consequential analytical execution before the analysis plan is approved.
3. No silent source mutation or unreviewed data repair.
4. Every material claim must link to data evidence, method, assumptions, and limitations.
5. Runtime verification and tests must be based on actual executions, not generated narratives.
6. Keep software verification distinct from statistical validation and domain acceptance.

## Recommended cross-agent prompt

"Use the Senior FDE workflow for product discovery, requirements, technical design, spec gating, implementation planning, and engineering handoff. Within the approved analytical scope, use senior-data's skills and agents for data ingestion, profiling, exploration, method selection, testing, modelling, explanation, and evidence-linked validation. Maintain separate software and analytical acceptance criteria. Do not claim either framework's checks have passed unless you ran them."

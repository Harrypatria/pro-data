# Provenance graph

Represent lineage as a directed acyclic graph where possible.

Node types: source, dataset_version, transformation, query, method_run, validation, finding, report, decision, deployment.

Edge types: derived_from, transformed_by, queried_by, calculated_by, validated_by, supports, included_in, informed.

Every edge should include actor, timestamp, version, and relevant parameters. Detect cycles and dangling references. A hash proves byte identity relative to a recorded digest, not source authenticity or analytical correctness.

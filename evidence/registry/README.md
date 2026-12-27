# Evidence registry

The registry should be append-only at the event level. Corrections create superseding records; they do not erase the audit history. Provide a user-facing correction/deletion process for personal data subject to applicable law and retention policy.

Recommended tables: `projects`, `tasks`, `sources`, `datasets`, `transformations`, `methods`, `evidence`, `findings`, `validation_runs`, `artifacts`, `decisions`, `audit_events`.

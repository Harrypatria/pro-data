# Security Policy

## Reporting a vulnerability

Please do **not** open a public GitHub issue for security problems. Email
**harry.patria1@gmail.com** (primary) or **hpatria85@gmail.com** with:

- a description of the issue,
- the affected component (skill, Rust crate, installer, CI workflow),
- reproduction steps or a minimal proof-of-concept, and
- the impact you observed or expect.

You will receive an acknowledgement within five working days. Coordinated
disclosure is preferred; a public advisory will be prepared once a fix or a
documented mitigation is available.

## Scope and threat model

Three components carry the most risk and get the most scrutiny:

1. **Agent Skills** (`skills/*/SKILL.md` and `scripts/`) are loaded into an AI
   coding agent's context. A malicious skill description could trick an agent
   into running attacker-chosen commands. Treat skill source as executable.
2. **The skill installer** (`scripts/install_agent_skills.py`) copies files
   into host directories on a contributor's machine. A compromised installer
   could write outside the project directory or exfiltrate files. Path
   normalisation and symlink handling must be reviewed on every change.
3. **The Rust CSV ingest path** (`crates/senior-data-core::ingest`) parses
   untrusted files. Changes to path handling, size limits, or encoding checks
   require an additional reviewer and must preserve: existence/is-file checks,
   the default 50 MiB size cap, explicit encoding, and inconsistent-column
   detection.

## Out of scope

- Denial of service caused by intentionally supplying an oversized or malformed
  file that `ingest_csv` correctly rejects.
- Issues in third-party AI agents, IDEs, or CI runners that host these skills.
- Social-engineering attacks on contributors unrelated to the code.

## Supported versions

The `main` branch receives security fixes. Tagged releases older than six
months are not supported; please upgrade.

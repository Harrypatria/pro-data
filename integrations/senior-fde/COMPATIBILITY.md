# Agent and model compatibility

senior-data uses the portable `SKILL.md` convention and small Markdown harness instructions. This improves portability across model-backed coding agents, but it does not guarantee identical skill loading, tool permissions, context limits, or execution semantics in every product.

| Harness | Integration included | Notes |
|---|---|---|
| Claude Code | `.claude-plugin/plugin.json`, `.claude/skills/` mirror | Plugin manifest and copied skill directories |
| OpenAI Codex | `.codex-plugin/plugin.json`, `AGENTS.md`, `.agents/skills/` mirror | Verify plugin support against installed Codex version |
| Cursor | `.cursor-plugin/plugin.json`, `.cursor/skills/` mirror | Repository instructions plus portable skills |
| Gemini CLI | `gemini-extension.json`, `GEMINI.md`, `.gemini/skills/` mirror | Context file and mirrored skills |
| OpenCode | `AGENTS.md`, `.agents/skills/` mirror | Uses portable skill layout where supported |
| GitHub Copilot | `.github/copilot-instructions.md`, `.github/skills/` mirror | Instructions and portable skill files |
| Other Agent Skills hosts | canonical `skills/*/SKILL.md` | Install the canonical skill folders using that host's documented mechanism |

A plugin manifest is an adapter, not a model integration. A provider API key, MCP server, connector, or tool permission must be configured separately by the user. Do not imply every agent host can execute the Rust CLI or access files without explicit local permissions.

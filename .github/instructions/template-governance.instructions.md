---
applyTo: "**/*"
---

# Template Governance Rules

- Keep project metadata synchronized with code changes. When a change modifies runtime, dependencies, commands, architecture, environments, deployment approach or release process, update all affected documentation and configuration in the same change (for example `README.md`, relevant docs under `docs/`, setup scripts, examples and CI references).
- Replace placeholders and template defaults when project facts are known. Do not leave stale placeholder text, fake names, example URLs, or generic commands in files that represent real project behavior.
- Preserve source-of-truth consistency. If a command or convention is changed in one place, update all other references to that command or convention.
- Do not modify files under `.github/workflows/` unless the user explicitly requests workflow changes.
- If workflow changes are explicitly requested, include only relevant workflow updates and keep trigger intent, permissions, required checks, artifact promotion path, and deployment gating aligned with project requirements.
- When scope is unclear, ask a focused clarification question before changing workflows or cross-cutting governance files.

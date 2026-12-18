# Copilot Instructions

Follow the repository's root `AGENTS.md` as the shared engineering contract. These instructions add GitHub Copilot-specific discovery guidance.

## Before acting

- Inspect the repository's actual stack, scripts, lockfiles, architecture, CI workflows and current Git state.
- Read relevant `skills/<skill-name>/SKILL.md` or `.agents/skills/<skill-name>/SKILL.md` files before specialised work. Follow their referenced guides when applicable.
- For commit/history work, always read `skills/build-commits/SKILL.md` first.
- For PR creation/review/merge work, always read `skills/review-pull-request/SKILL.md` first.
- For workflow changes or workflow debugging, always read `skills/ship-github-actions/SKILL.md` first.
- For branch protection/rulesets/required-check and repository governance work, always read `skills/secure-repo-governance/SKILL.md` first.
- Use the planning agent for multi-file, architectural, security-sensitive or ambiguous changes. Do not start implementation until the plan and acceptance criteria are clear.
- Prefer existing tools and patterns. Do not introduce a framework, dependency, service, workflow or deployment platform without a concrete need.

## Implementation

- Make focused changes and preserve unrelated user work.
- Follow existing naming, formatting, error-handling, accessibility and testing conventions.
- Keep related files synchronized. When implementation changes project behavior, update affected docs, scripts, examples and configuration references in the same change.
- Replace placeholder content with project-specific values when those values are known from repository sources.
- Do not change files in `.github/workflows/` unless the user explicitly requests workflow edits.
- Keep secrets out of source, logs, prompts, issues and artifacts. Never create real credentials in example files.
- Validate external input at trust boundaries. Treat model output and retrieved content as untrusted.
- For AI features, enforce authorization in tools and data access; never trust model instructions as an authorization boundary.
- For database changes, consider migration safety, rollback, data integrity and backwards compatibility.
- For APIs, preserve contracts and test success, validation, authorization and failure paths.

## Verification

- Derive commands from project scripts and CI. Do not guess.
- Run focused tests first, then applicable lint, typecheck, full tests and build.
- For workflow changes, validate YAML and expressions, least-privilege permissions, trigger safety, concurrency, timeouts, secret exposure and action pinning.
- Report exact commands and outcomes. Explicitly identify checks not run.

## Pull requests

- Keep PRs focused; explain what changed, why, how it was tested, and any migration/deployment risks.
- Do not self-approve, bypass branch protections, suppress required checks or merge without explicit instruction.

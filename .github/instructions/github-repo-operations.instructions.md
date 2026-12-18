---
applyTo: "**/*"
---

# GitHub Repo Operations Law

These rules are mandatory for all agents operating in this repository.

## Authority order

1. `AGENTS.md`
2. `.github/copilot-instructions.md`
3. Scoped rules in `.github/instructions/*.instructions.md`
4. Relevant skills under `skills/*/SKILL.md` and `.agents/skills/*/SKILL.md`

When rules conflict, the stricter rule applies.

## Mandatory skill usage for GitHub operations

Before performing any operation in these categories, the agent must read and follow the matching skill in full:

- Commits and history edits: `skills/build-commits/SKILL.md`
- Pull request authoring/review/merge: `skills/review-pull-request/SKILL.md`
- Workflow authoring/debugging: `skills/ship-github-actions/SKILL.md`
- Repository rulesets/protection/governance settings: `skills/secure-repo-governance/SKILL.md`

If a request spans multiple categories, apply all relevant skills.

## Non-negotiable behavior

- Do not bypass repository rules, branch protection, required checks, CODEOWNERS review, or environment approvals.
- Do not change `.github/workflows/*` unless the user explicitly requests workflow changes.
- Keep related docs, setup commands, examples, and config in sync with implementation changes.
- Replace placeholders and template defaults when project facts are known.
- Never claim checks passed unless commands or CI evidence confirm they passed.
- Ask before high-impact actions such as push, merge, force-push, rewriting shared history, or changing governance settings.

## PR and merge quality bar

- Use Conventional Commit PR titles.
- Keep PRs focused and reviewable; split broad changes.
- Ensure CI is green and blocking review feedback is resolved before merge.
- Preserve an auditable summary of what changed, why, risks, and rollback notes.

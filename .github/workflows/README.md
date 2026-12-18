# Repository workflows

Adopted from the Echotech delivery model and made stack-neutral. Node is detected from `package.json`; other stacks must add their own commands (see the root README).

| Workflow | Trigger | Purpose |
|---|---|---|
| `build.yml` (Build) | PR, merge queue, `workflow_call` | Install and build; record a deterministic SHA256 of `dist/` (or `none`). |
| `test.yml` (Test) | PR, merge queue, `workflow_call` | Lint and tests; `Template checks` job validates agents, skills, governance files and the shard planner. |
| `pr-policy.yml` (PR policy) | PR events incl. title/body edits and labels | Conventional Commit title; linked issue key in title, branch and `Fixes KEY-123` body (only when `vars.ISSUE_KEY_PREFIX` is set); `workflow-change-approved` label and placeholder scan. |
| `security.yml` (Security) | PR, merge queue, push to `main`, weekly, manual | Dependency review (PR), `npm audit` when a lockfile exists, committed-secret pattern backstop. |
| `release.yml` (Release) | push to `main` | Reuses Build then Test, then publishes `v<RELEASE_SERIES>.<run_number>` with `Validated revision` and `Build SHA256` in the notes. No stored artifacts. No automatic deploy unless native review is enabled. |
| `deploy.yml` (Deploy) | manual dispatch, `workflow_call` | Verifies tag, release, notes and approval policy; checks out the exact tagged commit, rebuilds and tests it, compares the checksum, runs `scripts/deploy.sh`, then verifies the live revision. |
| `reusable-test-shards.yml` | `workflow_call` | Optional balanced parallel test sharding. See `docs/test-sharding.md`. |

## Configuration (repository or environment variables)

| Variable | Default | Effect |
|---|---|---|
| `NODE_VERSION` | `22` | Node version for Build, Test and Deploy. |
| `ISSUE_KEY_PREFIX` | unset | Issue key such as `LIN` or `OFF`. Turns on linked-issue enforcement. |
| `RELEASE_SERIES` | `0.1` | Major.minor of release tags. |
| `DEPLOY_TARGETS` | `staging` | Comma list of provisioned targets. Others are refused. |
| `DEPLOY_ALLOWED_ACTOR` | repository owner | Only this login may dispatch a deploy when native review is off. |
| `NATIVE_DEPLOYMENT_REVIEW` | unset | `true` = require environment required-reviewers and auto-queue staging after each release. Use only on plans that support environment reviewers, after verifying them. |
| `STAGING_URL`, `PRE_PRODUCTION_URL`, `PRODUCTION_URL` | unset | Post-deploy verification URL and environment link. |
| `REVISION_HEADER` | unset | Response header that must equal the deployed commit SHA, e.g. `X-App-Revision`. |

Deploy credentials belong in environment-scoped secrets, mapped in the `Deploy` step of `deploy.yml`. Prefer OIDC where the provider supports it.

## Required checks

`Build`, `Test`, `Template checks`, `PR title`, `Verify linked issue`, `Workflow edits and placeholders`, `Review dependency changes`, `Dependency audit`, `Secret pattern scan`.

Renaming a job renames its check. Update branch rulesets in the same change.

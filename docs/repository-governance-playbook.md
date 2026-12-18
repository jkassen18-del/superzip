# Repository Governance Playbook

Use this after creating a new repository from the template to apply required protection settings.

## Preconditions

- GitHub CLI installed and authenticated (`gh auth status`)
- Repository admin permission
- Replace placeholders (`<owner>`, `<repo>`, `<team-slug>`, `<reviewer>`) with real values

## 1. Branch protection and required checks

Use branch rulesets in repository settings, or apply equivalent settings manually:

- Require pull request before merge
- Require at least 1 approval
- Require conversation resolution
- Require status checks:
  - `Build`
  - `Test`
  - `Template checks`
  - `PR title`
  - `Verify linked issue`
  - `Workflow edits and placeholders`
  - `Review dependency changes`
  - `Dependency audit`
  - `Secret pattern scan`
- Block force pushes and branch deletion

If merge queue is enabled, ensure required workflows also support `merge_group`.

## 2. Actions security baseline

- Set default `GITHUB_TOKEN` permissions to read-only
- Require approval for all outside collaborator workflow runs
- Restrict allowed actions according to organization policy

## 3. Environment protection for deployment

Create deployment environments and configure each one (`staging`,
`pre-production`, `production`):

- Required reviewers (`<team-slug>` or named users)
- Prevent self-review
- Restrict deployments to protected branches/tags
- Store deployment secrets at the environment scope
- Set `vars.DEPLOY_TARGETS` to the provisioned targets only (default `staging`)
- Set `vars.NATIVE_DEPLOYMENT_REVIEW=true` only after required reviewers are verified on the environment; otherwise only `vars.DEPLOY_ALLOWED_ACTOR` (default: repository owner) can dispatch a deploy
- Set `vars.ISSUE_KEY_PREFIX` (for example `LIN`) to enforce linked issues on pull requests

## 4. Governance labels

Create required labels used by CI policy:

- `workflow-change-approved` - required when a PR modifies `.github/workflows/*`

## 5. Verify protections

Open a test PR and confirm:

1. `Build` and `Test` run and pass on the PR.
2. PR validation jobs run and pass.
3. Editing a workflow without `workflow-change-approved` fails PR validation.
4. Workflow edit passes once the label is added.
5. Merge to `main` triggers `Release`, which reruns Build and Test and publishes
   `vX.Y.N` with `Validated revision` and `Build SHA256` in the notes.
6. Dispatching `Deploy` for that tag to an unprovisioned target fails in
   `Verify release and approval policy`; a provisioned target deploys only
   after the checksum matches and, with native review, after approval.

## 6. Ongoing maintenance

- Keep `AGENTS.md`, `.github/copilot-instructions.md`, and `.github/instructions/*.instructions.md` aligned.
- Keep required check names in branch protection synchronized with workflow/job names.
- Re-run template checks after governance updates:

```bash
python scripts/validate-template.py
python scripts/validate-governance-files.py
python -m unittest discover -s scripts/sharding -p 'test_*.py'
```

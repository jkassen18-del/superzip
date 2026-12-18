# superzip

Extract every common archive type, compact files with Windows' built-in compression, create archives, and copy or move with verification. A Tauri v2 app for Windows (.exe) and Android (.apk). Compaction is Windows-only.

## Develop

Needs Rust stable and Node 22. On Linux you also need the WebKitGTK 4.1 development packages.

```bash
npm ci
npm run dev        # run the app with the UI in ui/
npm run lint       # cargo fmt check + JS syntax check
npm test           # unit tests for crates/superzip-core
cargo test --workspace   # all Rust tests, including the Tauri crate
npm run build:app  # Windows NSIS installer in target/release/bundle/nsis/
```

Layout: `ui/` is the frontend, `src-tauri/` the app shell, and `crates/superzip-core/` holds the platform-independent logic. CI: `.github/workflows/app-build.yml` builds and size-checks the Windows installer and builds an unsigned Android APK on every PR. `.github/workflows/release.yml` signs the APK and attaches the .exe and .apk to each release on `main`.

### Android signing

Add these repository secrets to sign the APK with a stable key (needed so Android accepts updates): `ANDROID_KEYSTORE_BASE64` (base64 of the .jks), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and, if different from the store password, `ANDROID_KEY_PASSWORD`. Without them each release is signed with a one-off key, and users must uninstall before installing a new version.

---

# Universal GitHub Repository Template

A language-agnostic starting point for application repositories. It provides consistent Git conventions, pull-request and issue templates, baseline GitHub Actions, Dependabot, security/documentation files, and reusable AI-agent instructions, agents and skills.

> This template intentionally does not assume a programming language, package manager, build command, or deployment target. Add the relevant build and test commands after creating a repository from this template.

## Quick start

1. Create a repository from this template using **Use this template** in GitHub.
2. Choose a repository name and visibility.
3. Update this README with the application's purpose, stack, setup, and run instructions.
4. Open `.github/dependabot.yml` and enable only the package ecosystems used by this project.
5. Add the correct language-specific build, test, lint, and security workflows.
6. Configure repository rulesets / branch protection (see [Repository settings checklist](#repository-settings-checklist)).
7. Add maintainers to `.github/CODEOWNERS` if required.
8. Replace template placeholders with project-specific values and keep docs/config in sync with future code changes.

## Included

| Area | Included baseline |
|---|---|
| Git conventions | Commit message guide and commit template |
| Branches | Naming convention |
| Pull requests | PR template and title validation |
| Issues | Bug report and feature request forms |
| Dependencies | Dependabot configuration |
| CI | Build, Test, PR policy, Security, Release and Deploy workflows (Echotech delivery model) plus reusable parallel test sharding |
| Dependency security | Dependency review on pull requests |
| Security | Security policy and responsible disclosure guidance |
| Ownership | CODEOWNERS starter file |
| Consistency | EditorConfig and Git attributes |

## AI-assisted engineering

The template includes a shared `AGENTS.md`, GitHub Copilot instructions, specialised planner/implementer/reviewer agents, and an Agent Skills-compatible engineering workflow under `.agents/skills/`. The existing `skills/` library remains the specialist procedure catalogue.

- **Planner:** inspect the codebase, surface assumptions, define acceptance criteria and plan verification before non-trivial implementation.
- **Implementer:** follow the approved plan, preserve existing conventions, add tests and report exact validation results.
- **Reviewer:** independently inspect correctness, security, reliability, tests and CI/CD risks before merge.
- **Engineering workflow skill:** reusable inspect → plan → implement → verify → review → report procedure.

Keep always-loaded instructions concise. Put specialised procedures in on-demand skills and file-specific rules in `.github/instructions/`. Do not duplicate large instruction sets across agent files.

For GitHub repository operations, this template treats specific skills as mandatory operating procedures:

- Commit and history work: `skills/build-commits/SKILL.md`
- Pull requests and merges: `skills/review-pull-request/SKILL.md`
- Workflow authoring/debugging: `skills/ship-github-actions/SKILL.md`
- Governance and required-check settings: `skills/secure-repo-governance/SKILL.md`

These are enforced by `AGENTS.md`, `.github/copilot-instructions.md`, and `.github/instructions/github-repo-operations.instructions.md`.

CI also enforces two guardrails on pull requests:

- PRs that modify `.github/workflows/*` must include the label `workflow-change-approved`.
- Changed files are scanned for stale placeholder tokens such as `your-project-name`, `replace-me`, `changeme`, and `TODO: replace`.

Default pipeline shape in this template:

- Pre-merge (`pull_request`, `merge_group`): `Build`, `Test` (including `Template checks`), `PR policy` (title, linked issue, workflow label, placeholders) and `Security` (dependency review, audit, secret pattern scan).
- Post-merge (`push` to `main`): `Release` reuses `Build` and `Test`, then publishes a numbered tag whose notes record the validated revision and build checksum.
- Deployment is a deliberate `Deploy` dispatch of a published tag. It rebuilds the exact tagged commit, verifies the checksum, runs `scripts/deploy.sh` and verifies the live revision. Only targets in `vars.DEPLOY_TARGETS` are allowed.

See [.github/workflows/README.md](.github/workflows/README.md) for variables and required checks.

## Template governance defaults

This template ships with default agent governance to reduce drift as projects evolve:

- Agents must update relevant docs/config when project behavior changes.
- Placeholder text must be replaced once project facts are known.
- Workflow files under `.github/workflows/` should not be changed unless explicitly requested.

These rules are defined in `AGENTS.md`, `.github/copilot-instructions.md`, and `.github/instructions/template-governance.instructions.md`.

## Repository settings checklist

Configure these in **Settings** after creating the repository. Template files cannot enforce repository settings by themselves.

### Branch protection / rulesets

Protect your default branch (`main` or your chosen default branch):

- Require a pull request before merging.
- Require at least one approval where team size permits.
- Require approval of the most recent reviewable push, if appropriate.
- Require status checks that matter to this project.

Recommended required checks for this template:

- `Build`
- `Test`
- `Template checks`
- `PR title`
- `Verify linked issue`
- `Workflow edits and placeholders`
- `Review dependency changes`
- `Dependency audit`
- `Secret pattern scan`
- Require conversation resolution.
- Block force pushes and branch deletion.
- Restrict direct pushes to trusted maintainers where practical.
- Do not require signed commits unless your team has configured signing.

For a solo project, use sensible lightweight rules rather than making the repository impossible to maintain.

### Security settings

- Enable Dependabot alerts and security updates where available.
- Enable secret scanning and push protection where available on your plan.
- Enable the dependency graph.
- Enable private vulnerability reporting if supported and appropriate.
- Review Actions permissions; use read-only `GITHUB_TOKEN` permissions by default.
- Restrict which actions can run if your organisation has an approved-actions policy.

### GitHub Actions settings

- Set the default `GITHUB_TOKEN` permission to read-only.
- Allow GitHub Actions to create pull requests only if a workflow genuinely needs it.
- Use protected GitHub Environments for staging and production.
- Store credentials in GitHub Secrets or, preferably for supported cloud providers, use OIDC.
- Pin third-party Actions to verified full commit SHAs for high-assurance repositories.

See [CI/CD Blueprint](docs/ci-cd-blueprint.md) for pipeline stages and artifact promotion, and [Test Sharding](docs/test-sharding.md) for reusable parallel test execution, balanced planning and runner-efficient concurrency.

Use the [Repository Governance Playbook](docs/repository-governance-playbook.md) to apply branch protection, required checks, environment approvals, and policy labels after creating a repository from this template.

## GitHub Free runner strategy

GitHub Free documents up to 20 concurrent standard hosted jobs. That is a ceiling, not a target every workflow should consume. Use matrix parallelism only for useful coverage, cancel superseded PR checks, keep deployment concurrency separate, and monitor included usage. Public repositories receive free standard hosted runner usage; private-repository usage is subject to the account's included allowance and billing rules.

## Commit conventions

Use Conventional Commits:

`type(scope): short description`

Examples:

- `feat(auth): add password reset`
- `fix(api): handle empty response`
- `docs(readme): clarify local setup`
- `test(users): cover invalid email`
- `refactor(database): simplify connection handling`
- `build(deps): update runtime dependencies`
- `ci(actions): restrict workflow permissions`
- `chore(repo): update issue templates`

Common types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.

Use imperative, concise descriptions. Avoid messages such as `update`, `changes`, or `fixed stuff`.

## Branch naming

Use:

`type/short-description`

Examples:

- `feature/password-reset`
- `fix/login-redirect`
- `docs/api-setup`
- `refactor/user-service`
- `chore/dependency-updates`
- `hotfix/payment-timeout`

Keep branches short, lowercase, and use hyphens. Do not put credentials, customer data, or sensitive information in branch names.

If Linear is used for issues and/or projects

- `feature/lin-123-password-reset`
- `fix/lin-123-login-redirect`
- `docs/lin-123-api-setup`
- `refactor/lin-123-user-service`
- `chore/lin-123-dependency-updates`
- `hotfix/lin-123-payment-timeout`

## Pull request workflow

1. Create a branch from the latest default branch.
2. Make focused changes and commit using the conventions above.
3. Run relevant tests and checks locally.
4. Open a pull request using the template.
5. Explain what changed, why, and how it was tested.
6. Resolve review feedback and ensure required checks pass.
7. Merge using the repository's agreed merge strategy.
8. Delete the branch after merging.

## Adding a project-specific CI workflow

`Build`, `Test` and `Deploy` run Node commands when `package.json` exists and skip application steps otherwise. For another stack, edit the build and test steps in `build.yml`, `test.yml` and `deploy.yml` to run this repository's real commands, keep the job names so required checks still match, and implement `scripts/deploy.sh`. For example:

- Node.js: install with the lockfile (`npm ci`), lint, test, build.
- Python: install pinned dependencies, lint/type-check, test.
- .NET: restore, build, test.
- Java: use the project wrapper (`./mvnw` or `./gradlew`), test, package.
- PHP: Composer install, static analysis, tests.

Do not copy a build workflow from another language without checking its runtime, package manager, lockfile, and output paths.

## Releases and versioning

For applications that publish releases, use Semantic Versioning where it fits:

- `MAJOR`: incompatible changes.
- `MINOR`: backward-compatible functionality.
- `PATCH`: backward-compatible fixes.

Document any exceptions for internal applications or products that use a different release model.

## Further documentation

- GitHub Actions: https://docs.github.com/actions
- Dependabot: https://docs.github.com/code-security/dependabot
- Repository rulesets: https://docs.github.com/repositories/configuring-branches-and-merges-in-your-repository
- Conventional Commits: https://www.conventionalcommits.org/
- Semantic Versioning: https://semver.org/

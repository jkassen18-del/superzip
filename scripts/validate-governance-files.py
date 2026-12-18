#!/usr/bin/env python3
"""Validate that governance law files exist and keep required policy headings."""

from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]

REQUIRED = {
    "AGENTS.md": [
        "## GitHub operations law",
        "skills/build-commits/SKILL.md",
        "skills/review-pull-request/SKILL.md",
        "skills/ship-github-actions/SKILL.md",
        "skills/secure-repo-governance/SKILL.md",
    ],
    ".github/copilot-instructions.md": [
        "For commit/history work, always read `skills/build-commits/SKILL.md` first.",
        "For PR creation/review/merge work, always read `skills/review-pull-request/SKILL.md` first.",
        "For workflow changes or workflow debugging, always read `skills/ship-github-actions/SKILL.md` first.",
        "For branch protection/rulesets/required-check and repository governance work, always read `skills/secure-repo-governance/SKILL.md` first.",
    ],
    ".github/instructions/github-repo-operations.instructions.md": [
        "# GitHub Repo Operations Law",
        "## Mandatory skill usage for GitHub operations",
        "## Non-negotiable behavior",
    ],
    ".github/instructions/template-governance.instructions.md": [
        "# Template Governance Rules",
        "Do not modify files under `.github/workflows/` unless the user explicitly requests workflow changes.",
    ],
}

errors: list[str] = []

for relative, checks in REQUIRED.items():
    path = ROOT / relative
    if not path.is_file():
        errors.append(f"Missing required governance file: {relative}")
        continue

    content = path.read_text(encoding="utf-8")
    if not content.strip():
        errors.append(f"Governance file is empty: {relative}")
        continue

    for snippet in checks:
        if snippet not in content:
            errors.append(f"{relative}: missing required policy snippet: {snippet}")

if errors:
    print("Governance validation failed:")
    for error in errors:
        print(f" - {error}")
    sys.exit(1)

print(f"Governance validation passed ({len(REQUIRED)} files checked).")

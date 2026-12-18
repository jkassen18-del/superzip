#!/usr/bin/env python3
"""Validate PR changes for workflow-approval label and stale placeholders."""

from pathlib import Path
import argparse
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]

WORKFLOW_LABEL = "workflow-change-approved"

PLACEHOLDER_PATTERNS = [
    "your-project-name",
    "replace-me",
    "changeme",
    "todo: replace",
    "tbd",
    "<owner>/<repo>",
]

TEXT_EXTENSIONS = {
    ".md",
    ".txt",
    ".yml",
    ".yaml",
    ".json",
    ".toml",
    ".ini",
    ".cfg",
    ".conf",
    ".env",
    ".py",
    ".js",
    ".ts",
    ".sh",
    ".ps1",
}

EXCLUDE_PATHS = {
    ".github/pull_request_template.md",
    ".github/PULL_REQUEST_TEMPLATE.md",
    "README.md",
    "scripts/validate_pr_changes.py",
}


def changed_files(base_sha: str, head_sha: str) -> list[str]:
    cmd = ["git", "diff", "--name-only", "--diff-filter=AM", base_sha, head_sha]
    result = subprocess.run(cmd, check=True, capture_output=True, text=True, cwd=ROOT)
    files = [line.strip() for line in result.stdout.splitlines() if line.strip()]
    return files


def has_workflow_changes(files: list[str]) -> bool:
    return any(path.startswith(".github/workflows/") for path in files)


def find_placeholders(files: list[str]) -> list[str]:
    findings: list[str] = []

    for relative in files:
        if relative in EXCLUDE_PATHS:
            continue

        path = ROOT / relative
        if not path.is_file():
            continue

        # Skip markdown docs to avoid false positives on explanatory template text.
        if path.suffix.lower() == ".md":
            continue

        if path.suffix.lower() not in TEXT_EXTENSIONS and "." in path.name:
            continue

        try:
            content = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue

        lowered = content.lower()
        for pattern in PLACEHOLDER_PATTERNS:
            if pattern in lowered:
                findings.append(f"{relative}: contains placeholder token '{pattern}'")

    return findings


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--base-sha", required=True)
    parser.add_argument("--head-sha", required=True)
    parser.add_argument("--labels", default="")
    args = parser.parse_args()

    files = changed_files(args.base_sha, args.head_sha)
    labels = {label.strip() for label in args.labels.split(",") if label.strip()}

    errors: list[str] = []

    if has_workflow_changes(files) and WORKFLOW_LABEL not in labels:
        errors.append(
            "PR modifies .github/workflows/* but is missing required label "
            f"'{WORKFLOW_LABEL}'."
        )

    placeholder_findings = find_placeholders(files)
    errors.extend(placeholder_findings)

    if errors:
        print("PR policy validation failed:")
        for error in errors:
            print(f" - {error}")
        return 1

    print("PR policy validation passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

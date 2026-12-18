#!/usr/bin/env bash
# Deployment hook called by .github/workflows/deploy.yml after the exact release
# revision has been rebuilt, tested and checksum-verified on the runner.
#
# Usage: scripts/deploy.sh <target> <tag> <revision>
#   target    staging | pre-production | production
#   tag       published release tag, e.g. v0.1.42
#   revision  full commit SHA the tag points to
#
# Implement the provider-specific deploy for this repository here, for example
# `npx wrangler deploy`, `az webapp deploy`, `kubectl set image`, or `flyctl deploy`.
# Read credentials from environment variables mapped in deploy.yml; never echo them.
# The template ships without a deployment target, so this hook fails closed.
set -euo pipefail

target="${1:?target required}"
tag="${2:?tag required}"
revision="${3:?revision required}"

echo "No deployment is configured for this repository (target=${target}, tag=${tag}, revision=${revision})." >&2
echo "Implement scripts/deploy.sh before enabling the Deploy workflow." >&2
exit 1

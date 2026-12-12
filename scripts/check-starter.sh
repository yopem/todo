#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 1 ]]; then
  echo 'Usage: bash scripts/check-starter.sh PATH_TO_OTHER_REPOSITORY' >&2
  exit 2
fi
project=$(cd "$(dirname "$0")/.." && pwd)
shared=(
  .agents/skills .cargo/config.toml .dockerignore .gitattributes .gitignore
  .node-version AGENTS.md build.rs lefthook.yml rust-toolchain.toml rustfmt.toml tsconfig.json
  scripts/check-starter.sh scripts/check-starter.test.sh scripts/git-hooks.sh scripts/git-hooks.test.sh
  public/favicon.ico public/icons public/og.png
  resources/js/components/brand-logo-path.ts resources/js/components/brand-logo.tsx
  resources/js/components/ui resources/js/hooks/use-event-callback.ts
  resources/js/lib/register-service-worker.ts resources/js/lib/stylex.ts
  resources/js/styles/tokens.stylex.ts resources/js/themes
  resources/views/icons.html resources/views/sign-in-error.html
  src/config/cors.rs src/config/database.rs src/http/handlers/readiness.rs
  src/http/oidc.rs src/routes/api.rs tests/readiness.rs
)
reports=$(mktemp -d)
trap 'rm -rf "$reports"' EXIT
git -C "$1" ls-tree -r --full-tree HEAD -- "${shared[@]}" > "$reports/reference"
git -C "$project" ls-tree -r --full-tree HEAD -- "${shared[@]}" > "$reports/current"
diff -u --label reference --label current "$reports/reference" "$reports/current"

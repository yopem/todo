#!/usr/bin/env bash
set -euo pipefail
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
export GIT_AUTHOR_NAME=Test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=Test GIT_COMMITTER_EMAIL=test@example.com
mkdir -p "$root/base/scripts" "$root/base/resources/js/components/ui"
cp "$(dirname "$0")/check-starter.sh" "$root/base/scripts/"
cd "$root/base"
git init -q
printf 'same\n' > tsconfig.json
printf 'button\n' > resources/js/components/ui/button.tsx
git add . && git commit -qm base
git clone -q . "$root/consumer app"
cd "$root/consumer app"
printf 'local\n' > README.md
git add . && git commit -qm local
printf 'unstaged\n' > tsconfig.json
bash scripts/check-starter.sh ../base
rm resources/js/components/ui/button.tsx
printf 'input\n' > resources/js/components/ui/input.tsx
git add -A && git commit -qm drift
if bash scripts/check-starter.sh ../base > "$root/diff"; then exit 1; fi
for file in tsconfig.json button.tsx input.tsx; do grep -Fq "$file" "$root/diff"; done
if bash scripts/check-starter.sh "$root/missing" 2>/dev/null; then exit 1; fi
printf 'Starter comparison passed.\n'

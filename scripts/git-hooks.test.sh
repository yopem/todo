#!/usr/bin/env bash
set -euo pipefail
hook=$(cd "$(dirname "$0")" && pwd)/git-hooks.sh
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
mkdir "$root/repo" "$root/bin"
export PATH="$root/bin:$PATH" HOOK_TEST_LOG="$root/log"
cd "$root/repo"
git init -q
git config user.email test@example.com
git config user.name Test
git remote add origin example:origin
printf committed > value.txt
git add . && git commit -qm initial
tip=$(git rev-parse HEAD)
printf staged > value.txt
git add value.txt
printf unstaged > value.txt
printf untracked > untracked.txt
for tool in vp cargo; do
  printf '#!/usr/bin/env bash\nprintf "%%s:%%s\n" "%s" "$(< value.txt)" >> "$HOOK_TEST_LOG"\n' "$tool" > "$root/bin/$tool"
  chmod +x "$root/bin/$tool"
done
bash "$hook" pre-commit > "$root/output" 2>&1
grep -q 'vp:staged' "$HOOK_TEST_LOG"
grep -q 'unsupported' "$root/output"
[[ $(< value.txt) == unstaged && $(git show :value.txt) == staged && $(< untracked.txt) == untracked ]]
printf 'if\n' > broken.sh
git add broken.sh
printf '#!/bin/bash\n' > broken.sh
if bash "$hook" pre-commit > "$root/output" 2>&1; then exit 1; fi
grep -q 'syntax error' "$root/output"
git restore --staged -- broken.sh
: > "$HOOK_TEST_LOG"
zero=0000000000000000000000000000000000000000
printf 'refs/heads/main %s refs/heads/main %s\n' "$tip" "$zero" | bash "$hook" pre-push origin example:origin
grep -q 'vp:committed' "$HOOK_TEST_LOG"
: > "$HOOK_TEST_LOG"
printf 'bad input\n' | bash "$hook" pre-push other example:other
[[ ! -s $HOOK_TEST_LOG ]]
if printf 'bad input\n' | bash "$hook" pre-push origin example:origin; then exit 1; fi
printf '(delete) %s refs/heads/old %s\n' "$zero" "$tip" | bash "$hook" pre-push origin example:origin
[[ ! -s $HOOK_TEST_LOG ]]
git tag -a v1 -m test
tag=$(git rev-parse v1)
printf 'refs/tags/v1 %s refs/tags/v1 %s\nrefs/heads/main %s refs/heads/main %s\n' "$tag" "$zero" "$tip" "$zero" | bash "$hook" pre-push other example:origin
[[ $(wc -l < "$HOOK_TEST_LOG") -eq 6 ]]
[[ $(< value.txt) == unstaged && $(git show :value.txt) == staged && $(< untracked.txt) == untracked ]]
printf 'Focused hook tests passed\n'

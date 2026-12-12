#!/usr/bin/env bash
set -euo pipefail

report_files() {
  local path
  while IFS= read -r -d '' path; do
    case "$path" in
      *.rs|*.ts|*.tsx|*.js|*.jsx|*.mjs|*.cjs|*.json|*.css|*.html|*.md|*.toml|*.yaml|*.yml|*.lock|*.svg|*.png|*.ico|*.webmanifest|*.sql|*.sh|.gitignore|.env.example|.node-version|LICENSE|Dockerfile) ;;
      *) printf 'Warning: unsupported changed file type requires review: %q\n' "$path" >&2 ;;
    esac
  done
}

check_snapshot() (
  local tree=$1 temporary snapshot name path
  temporary=$(mktemp -d "${TMPDIR:-/tmp}/git-hooks.XXXXXXXX")
  trap 'rm -rf "$temporary"' EXIT
  snapshot=$temporary/snapshot
  mkdir "$snapshot"
  git ls-tree -r "$tree" > "$temporary/tree"
  if grep -q '^160000 ' "$temporary/tree"; then
    echo 'Snapshots with submodules are not supported' >&2
    exit 1
  fi
  GIT_INDEX_FILE="$temporary/index" git read-tree "$tree"
  GIT_INDEX_FILE="$temporary/index" git checkout-index --all --prefix="$snapshot/"
  git ls-tree -r --name-only -z "$tree" > "$temporary/paths"
  cd "$snapshot"
  while IFS= read -r -d '' path; do
    if [[ $path == *.sh ]]; then bash -n -- "./$path"; fi
  done < "$temporary/paths"
  while IFS='=' read -r name _; do
    [[ $name != GIT_* ]] || unset "$name"
  done < <(env)
  export LEFTHOOK=0
  for name in install check types fmt cargo-check clippy; do
    printf 'Checking %s: %s\n' "$tree" "$name"
    case "$name" in
      install) vp install --frozen-lockfile ;;
      check) vp run check ;;
      types) vp run types:check ;;
      fmt) cargo fmt -- --check ;;
      cargo-check) cargo check --all-targets --locked ;;
      clippy) cargo clippy --all-targets --locked -- -D warnings ;;
    esac
  done
)

if [[ ${1:-} == pre-commit && $# == 1 ]]; then
  git diff --cached --name-only -z --no-renames --diff-filter=ACMRT | report_files
  check_snapshot "$(git write-tree)"
  exit
fi
if [[ ${1:-} != pre-push || $# != 3 || -z $2 || -z $3 ]]; then
  echo 'Invalid hook arguments' >&2
  exit 1
fi
remote=$2 url=$3
if ! origin=$(git remote get-url --push --all origin 2>/dev/null); then
  if [[ $remote == origin ]]; then echo 'Cannot resolve origin URL' >&2; exit 1; fi
  exit 0
fi
if [[ $remote != origin ]] && ! printf '%s\n' "$origin" | grep -Fxq -- "$url"; then exit 0; fi

declare -A commits=()
while IFS= read -r line || [[ -n $line ]]; do
  [[ -n $line ]] || continue
  read -r -a fields <<< "$line"
  if [[ ${#fields[@]} != 4 || ! ${fields[1]} =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ || ! ${fields[3]} =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]] ||
    { [[ ${fields[0]} != HEAD && ${fields[0]} != '(delete)' ]] && ! git check-ref-format "${fields[0]}"; } ||
    ! git check-ref-format "${fields[2]}"; then
    echo 'Invalid pre-push ref' >&2
    exit 1
  fi
  [[ ! ${fields[1]} =~ ^0+$ ]] || continue
  commit=$(git rev-parse --verify "${fields[1]}^{commit}") || { echo 'Unsupported pushed ref' >&2; exit 1; }
  commits[$commit]=1
done
for commit in "${!commits[@]}"; do
  git ls-tree -r --name-only -z "$commit" | report_files
  check_snapshot "$commit"
done

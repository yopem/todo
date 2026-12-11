#!/bin/bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT

export PATH="$tmp:$PATH" COMMAND_LOG="$tmp/commands"
export APP_ENV=production APP_KEY=test-key

printf '%s\n' '#!/bin/bash' 'printf "%s\n" "todo $*" >> "$COMMAND_LOG"' > "$tmp/todo"
printf '%s\n' '#!/bin/bash' 'exec sleep 60' > "$tmp/node"
chmod +x "$tmp/todo" "$tmp/node"

bash "$root/docker-entrypoint.sh" serve --port 8000
[[ $(<"$COMMAND_LOG") == 'todo serve --port 8000' ]]

bash "$root/docker-entrypoint.sh" migrate --force
[[ $(<"$COMMAND_LOG") == $'todo serve --port 8000\ntodo migrate --force' ]]

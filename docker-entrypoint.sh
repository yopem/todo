#!/bin/bash
set -eu

if [[ ${APP_ENV:-production} == production ]]; then
    export APP_DEBUG=false
fi

if [[ ${1:-} != serve ]]; then
    exec todo "$@"
fi

if [[ -z ${APP_KEY:-} ]]; then
    printf '%s\n' 'Set APP_KEY before starting Todo.' >&2
    exit 1
fi

todo migrate --force

node bootstrap/ssr/app.js &
ssr_pid=$!
todo "$@" &
app_pid=$!

stop() {
    kill "$app_pid" 2>/dev/null || true
    wait "$app_pid" 2>/dev/null || true
    kill "$ssr_pid" 2>/dev/null || true
    wait "$ssr_pid" 2>/dev/null || true
}

trap 'stop; exit 0' TERM INT
status=0
wait -n "$app_pid" "$ssr_pid" || status=$?
stop
exit "$status"

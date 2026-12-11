#!/bin/bash
set -euo pipefail

origin=${1:?Pass the local app origin after you build the client assets.}

curl -fsS "$origin/site.webmanifest" | grep -q '"display": "standalone"'
curl -fsS "$origin/offline.html" | grep -q 'You are offline'
headers=$(curl -fsSI "$origin/sw.js" | tr -d '\r')
grep -iq '^cache-control: no-cache$' <<< "$headers"
grep -iq '^service-worker-allowed: /$' <<< "$headers"
worker=$(curl -fsS "$origin/sw.js")
grep -q 'offline.html' <<< "$worker"

printf '%s\n' 'PWA delivery checks passed'

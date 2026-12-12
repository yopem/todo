#!/bin/bash
set -euo pipefail

origin=${1:?Pass the local app origin after you build the client assets.}

curl -fsS "$origin/site.webmanifest" | grep -q '"display": "standalone"'
offline_response=$(curl -fsSi "$origin/offline.html" | tr -d '\r')
offline_headers=${offline_response%%$'\n\n'*}
nonce=$(sed -nE "s/^content-security-policy:.*script-src 'nonce-([^']+)'.*/\1/p" <<< "$offline_headers")
test -n "$nonce"
! grep -iq '^set-cookie:' <<< "$offline_headers"
offline=${offline_response#*$'\n\n'}
grep -q 'You are offline' <<< "$offline"
grep -q 'name="robots" content="noindex, nofollow"' <<< "$offline"
grep -qE "<script[^>]*nonce=\"$nonce\"" <<< "$offline"
grep -qE 'href="/build/assets/[^" ]+\.css"' <<< "$offline"
grep -qE 'src="/build/assets/[^" ]+\.js"' <<< "$offline"
headers=$(curl -fsSI "$origin/sw.js" | tr -d '\r')
grep -iq '^cache-control: no-cache$' <<< "$headers"
grep -iq '^service-worker-allowed: /$' <<< "$headers"
worker=$(curl -fsS "$origin/sw.js")
grep -Eq '"?url"?:"offline\.html"' <<< "$worker"
grep -Eq '"?url"?:"icons/favicon\.svg"' <<< "$worker"
for asset in $(grep -oE '(/build/assets/[^" ]+\.(js|css))' <<< "$offline"); do
  grep -Fq "${asset#/}" <<< "$worker"
  curl -fsS -o /dev/null "$origin$asset"
done

printf '%s\n' 'PWA delivery checks passed'

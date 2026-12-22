#!/bin/zsh
# Spike 0, item 5: what a dedicated token can do on one host. Prints statuses and headers, never the token or any body.
# Usage: check-token.sh [host]    host is github.com (default) or <tenant>.ghe.com, a URL is cut down to its host.
# The token is read without echo.
set -u
HOST=${1:-github.com}; HOST=${HOST#*://}; HOST=${HOST%%/*}
if [[ $HOST == github.com ]]; then API=https://api.github.com; else API=https://api.$HOST; fi
read -s "T?Token for $HOST: "; echo
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT

call() { # name method endpoint [json body]  (not "path": in zsh that is tied to PATH)
  local name=$1 method=$2 endpoint=$3 body=${4:-}
  local args=(-sS -o "$W/body" -D "$W/head" -w '%{http_code}' -X "$method" "$API$endpoint" -H 'Accept: application/vnd.github+json' -K -)
  [[ -n $body ]] && args+=(-H 'Content-Type: application/json' --data "$body")
  local code; code=$(printf 'header = "Authorization: Bearer %s"\n' "$T" | curl "${args[@]}" 2>&1) || { echo "$name: curl failed: $code"; return; }
  echo "$name -> $code"
  grep -iE '^(x-oauth-scopes|x-github-sso|x-ratelimit-limit|x-poll-interval|github-authentication-token-expiration|etag):' "$W/head" | tr -d '\r' | sed 's/^/    /'
  [[ $name == graphql ]] && { [[ $code == 200 ]] && ! grep -q '"errors"' "$W/body" && echo "    graphql ok" || echo "    graphql not ok"; }
}

call "GET /user" GET /user
call "GET /notifications (1 item)" GET '/notifications?per_page=1'
call graphql POST /graphql '{"query":"query { viewer { login } rateLimit { limit remaining cost } search(type: ISSUE, query: \"is:pr is:open author:@me\", first: 1) { issueCount } }"}'
echo "Look for: 200 on all three; x-github-sso present means the token still needs SAML authorisation; a classic token lists its scopes, a fine-grained one lists none."

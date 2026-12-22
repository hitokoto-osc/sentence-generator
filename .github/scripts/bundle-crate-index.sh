#!/usr/bin/env bash
set -euo pipefail

# Both hitokoto-bundle-* names share this crates.io sparse index prefix.
file="$RUNNER_TEMP/$1.index"
code=$(curl -sS --retry 3 --max-time 30 -o "$file" -w '%{http_code}' \
  "https://index.crates.io/hi/to/$1")
case "$code" in
  404) echo missing ;;
  200)
    jq -ers --arg name "$1" --arg version "$2" '
      if length == 0 or any(.name != $name or (.vers | type) != "string") then
        error("Invalid crate index")
      elif any(.vers == $version and .yanked == false) then "published"
      elif any(.vers == $version) then error("Version unavailable or yanked")
      else "missing" end' "$file" ;;
  *) echo "::error::Index lookup failed for $1 (HTTP $code)" >&2; exit 1 ;;
esac

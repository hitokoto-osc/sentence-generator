#!/usr/bin/env bash
set -euo pipefail

changelog=$1
section=$2
tag=$3

# Render the section from the tag's checkout first; only write to current master.
tag_commit=$(git rev-parse "refs/tags/$tag^{commit}")
git fetch --no-tags origin master:refs/remotes/origin/master
git checkout --detach origin/master
git merge-base --is-ancestor "$tag_commit" HEAD
python .github/scripts/record-changelog.py "$changelog" "$section" "$tag"
git add -- "$changelog"
if git diff --cached --quiet; then
  exit 0
fi

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git commit -m "chore(release): record $tag changelog"
# A concurrent master update must fail rather than overwrite another change.
git push origin HEAD:refs/heads/master

#!/bin/sh
set -eu

remote=${1:?usage: publish.sh <git remote url>}
dist=$(cd "$(dirname "$0")/dist" && pwd)
revision=$(git -C "$dist" rev-parse --short HEAD)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

git init -q "$work"
cd "$work"
git checkout -q --orphan gh-pages
git remote add origin "$remote"
if git ls-remote --exit-code origin refs/heads/gh-pages >/dev/null; then
	git fetch -q --depth 1 origin gh-pages
	git reset -q FETCH_HEAD
fi
cp -R "$dist/." .
git add -A
if git diff --cached --quiet; then
	echo "The published site is already up to date."
	exit 0
fi
git -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
	commit -qm "Publish site from $revision"
git push -q origin gh-pages

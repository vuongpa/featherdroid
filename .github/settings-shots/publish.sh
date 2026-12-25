#!/bin/sh
set -u
remote="https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"
checkout=$(mktemp -d)
git -C "$checkout" init -q
cp -R out/. "$checkout/"
git -C "$checkout" add -A
git -C "$checkout" -c user.name=ci -c user.email=ci@users.noreply.github.com commit -qm shots
git -C "$checkout" push -q "$remote" "HEAD:refs/heads/settings-shots-$GITHUB_RUN_NUMBER"

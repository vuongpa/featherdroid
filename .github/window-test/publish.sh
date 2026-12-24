#!/bin/sh
set -eu
source=$1
folder=$2
mode=${3:-append}
remote="https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"
checkout=$(mktemp -d)
git -C "$checkout" init -q
if [ "$mode" = append ] && git -C "$checkout" fetch -q --depth 1 "$remote" window-shots; then
	git -C "$checkout" checkout -q FETCH_HEAD
fi
mkdir -p "$checkout/$folder"
cp -R "$source"/. "$checkout/$folder/"
git -C "$checkout" add -A
git -C "$checkout" -c user.name=ci -c user.email=ci@users.noreply.github.com commit -qm "$folder"
git -C "$checkout" push -qf "$remote" HEAD:refs/heads/window-shots

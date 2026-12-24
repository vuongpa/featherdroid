#!/bin/sh
set -u
source=$1
folder=$2
remote="https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"
for attempt in 1 2 3 4 5 6; do
	checkout=$(mktemp -d)
	git -C "$checkout" init -q
	if git -C "$checkout" fetch -q --depth 1 "$remote" window-shots; then
		git -C "$checkout" checkout -q FETCH_HEAD
	fi
	mkdir -p "$checkout/$folder"
	cp -R "$source"/. "$checkout/$folder/"
	git -C "$checkout" add -A
	git -C "$checkout" -c user.name=ci -c user.email=ci@users.noreply.github.com commit -qm "$folder"
	git -C "$checkout" push -q "$remote" HEAD:refs/heads/window-shots && exit 0
	sleep $((attempt * 5))
done
exit 1

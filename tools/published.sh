#!/usr/bin/env bash
# Succeeds when desktop-latest already holds the named file built from $GITHUB_SHA.
label=$(gh api "repos/$GH_REPO/releases/tags/desktop-latest" --jq ".assets[] | select(.name == \"$1\") | .label" 2>/dev/null) || exit 1
[ -n "$GITHUB_SHA" ] && [[ "$label" == *"$GITHUB_SHA"* ]]

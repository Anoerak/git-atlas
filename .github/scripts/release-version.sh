#!/usr/bin/env bash
# Works out what to release for one app and prints version=, tag=, channel= and publish= lines.
# Usage: release-version.sh <vscode|linux|macos>. BEFORE is the commit main was at, ASKED the app chosen by hand.
set -euo pipefail

app=$1

# "<X.Y.Z> <macOS build number or -> <channel>" as written at a commit
state_at() {
    local version build=- channel project
    case $app in
        vscode) version=$(git show "$1:apps/vscode/package.json" | jq -r .version) ;;
        linux) version=$(git show "$1:apps/linux/Cargo.toml" | sed -n 's/^version = "\(.*\)"/\1/p' | head -n 1) ;;
        macos)
            project=$(git show "$1:apps/macos/tools/gen-xcodeproj.py")
            version=$(sed -n 's/.*"MARKETING_VERSION": "\(.*\)".*/\1/p' <<< "$project" | head -n 1)
            build=$(sed -n 's/.*"CURRENT_PROJECT_VERSION": "\(.*\)".*/\1/p' <<< "$project" | head -n 1) ;;
        *) echo "Unknown app '$app'" >&2; return 1 ;;
    esac
    # Commits from before the channel files keep what they released as.
    channel=$(git show "$1:apps/$app/release-channel" 2> /dev/null | tr -d '[:space:]') || channel=""
    if [[ -z $channel ]]; then [[ $app == macos ]] && channel=beta || channel=stable; fi
    echo "$version $build $channel"
}

now=$(state_at HEAD)
read -r version build channel <<< "$now"
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::Unreadable version '$version'" >&2; exit 1; }
[[ $channel =~ ^(stable|rc|beta)$ ]] || { echo "::error::apps/$app/release-channel must be stable, rc or beta, not '$channel'" >&2; exit 1; }

done_already=false
if [[ $channel != stable ]]; then
    if [[ $app == macos ]]; then
        number=$build
    else
        prefix="$app-v$version-$channel."
        last=$(git tag -l "$prefix*" | sed "s/^.*\.//" | sort -n | tail -n 1)
        number=$((${last:-0} + 1))
        # Running the workflow again on the same commit must not cut a second one.
        if git tag --points-at HEAD | grep -q "^${prefix//./\\.}"; then done_already=true; fi
    fi
    version="$version-$channel.$number"
fi
tag="$app-v$version"
if git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then done_already=true; fi

publish=false
if [[ $done_already == false ]]; then
    previous=$(state_at "${BEFORE:-none}" 2> /dev/null || true)
    if [[ ${ASKED:-} == "$app" || (-n $previous && $previous != "$now") ]]; then publish=true; fi
fi

printf 'version=%s\ntag=%s\nchannel=%s\npublish=%s\n' "$version" "$tag" "$channel" "$publish"

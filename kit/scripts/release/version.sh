#!/bin/bash

# Version rules of `make release`. Sourced by scripts/release/form.sh, so it only defines functions.
# A release tag is v<YY>.<M>.<N>, and a pre-release adds -alpha.<N>, -beta.<N> or -rc.<N>.

RELEASE_TAG_RE='^v[0-9]+\.[0-9]+\.[0-9]+(-(alpha|beta|rc)\.[0-9]+)?$'

release_valid_tag() {
    [[ $1 =~ $RELEASE_TAG_RE ]]
}

# Sortable key of a tag: the three numbers, then alpha < beta < rc < stable, then the pre-release counter.
release_key() {
    local tag=${1#v} base rank=3 count=0 pre y m p
    base=${tag%%-*}
    if [[ $tag == *-* ]]; then
        pre=${tag#*-}
        count=${pre#*.}
        case ${pre%%.*} in
            alpha) rank=0 ;;
            beta) rank=1 ;;
            rc) rank=2 ;;
        esac
    fi
    IFS=. read -r y m p <<<"$base"
    printf '%06d%06d%06d%d%06d' $((10#$y)) $((10#$m)) $((10#$p)) "$rank" $((10#$count))
}

# The highest release tag among the lines on stdin. Other tags, such as 2.64.2, are ignored.
release_latest() {
    local tag
    while read -r tag; do
        if release_valid_tag "$tag"; then
            echo "$(release_key "$tag") $tag"
        fi
    done | sort | tail -1 | cut -d' ' -f2
}

# The kind of a tag: alpha, beta, rc or stable.
release_kind() {
    local tag=${1#v}
    if [[ $tag == *-* ]]; then
        tag=${tag#*-}
        echo "${tag%%.*}"
    else
        echo stable
    fi
}

# The tag a release's notes start from: the last stable tag for a stable release, and the newest tag of any kind for a
# pre-release, because a stable release made after the last pre-release already shipped what that pre-release had.
# Reads the tags on stdin. Arguments: the type of the new release.
release_notes_start() {
    local tags tag
    tags=$(cat)
    if [[ $1 != stable ]]; then
        release_latest <<<"$tags"
        return
    fi
    while read -r tag; do [[ $(release_kind "$tag") == stable ]] && echo "$tag"; done <<<"$tags" | release_latest
}

# Versions worth offering for a release of the given type, best first, all higher than the latest tag.
# Arguments: latest tag, type (alpha|beta|rc|stable), then the open milestone versions.
release_suggest() {
    local latest=$1 type=$2 kind tag base count y m p patch milestone candidate
    shift 2
    tag=${latest#v}
    base=${tag%%-*}
    kind=$(release_kind "$latest")
    count=0
    if [[ $kind != stable ]]; then
        count=${tag##*.}
    fi
    IFS=. read -r y m p <<<"$base"
    patch="v$y.$m.$((10#$p + 1))"

    {
        if [[ $type == stable ]]; then
            if [[ $kind != stable ]]; then
                echo "v$base"
            fi
            echo "$patch"
            for milestone in "$@"; do echo "v$milestone"; done
        else
            if [[ $kind == "$type" ]]; then
                echo "v$base-$type.$((10#$count + 1))"
            elif [[ $kind != stable ]]; then
                echo "v$base-$type.1"
            fi
            echo "$patch-$type.1"
            for milestone in "$@"; do echo "v$milestone-$type.1"; done
        fi
    } | while read -r candidate; do
        if [[ $(release_key "$candidate") > $(release_key "$latest") ]]; then
            echo "$candidate"
        fi
    done | awk '!seen[$0]++'
}

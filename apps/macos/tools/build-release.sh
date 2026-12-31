#!/bin/bash
# Builds the download of Git Atlas: archived in Release, signed with your Developer ID, notarized by Apple and stapled, then
# packed as dist/GitAtlas-<version>.zip. Only Apple's notary service is sent anything.
#
#   TEAM=<team id> tools/build-release.sh [--profile <name>] [--no-notarize]
#
# --profile      the Keychain name of your notary credentials (git-atlas-notary). Store them once, answering its questions:
#                xcrun notarytool store-credentials git-atlas-notary
# --no-notarize  stop after signing, to check the build. The file name says so: it is not one to publish.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
profile=git-atlas-notary
notarize=yes
while [ $# -gt 0 ]; do
  case "$1" in
    --profile) profile="${2:?--profile needs a name}"; shift 2 ;;
    --no-notarize) notarize=no; shift ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
fail() { echo "$1" >&2; exit 1; }
team="${TEAM:-}"
[ -n "$team" ] || fail "Give your team: TEAM=<team id>"

# A download comes from a commit, so that it can be built again and its About window names it.
commit="$(git -C "$here" rev-parse --short=12 HEAD)"
if [ -n "$(git -C "$here" status --porcelain)" ]; then
  [ "$notarize" = no ] || fail "The checkout has uncommitted changes. Commit them first."
  commit="$commit-dirty"
fi
security find-identity -v -p codesigning | grep -q '"Developer ID Application:' || fail "No Developer ID Application certificate in the Keychain."
# Asked before the build, which takes minutes.
if [ "$notarize" = yes ] && ! xcrun notarytool history --keychain-profile "$profile" > /dev/null 2>&1; then
  fail "No working notary credentials under \"$profile\". Store them once:  xcrun notarytool store-credentials $profile"
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
log="${TMPDIR:-/tmp}/git-atlas-release.log"
run() {
  "$@" >> "$log" 2>&1 || { grep -E 'error:' "$log" | sort -u | head -20 >&2; fail "Failed: $1 $2 ... The whole output is in $log"; }
}
: > "$log"

python3 -I "$here/tools/gen-xcodeproj.py" > /dev/null
echo "Archiving $commit"
run xcodebuild -project "$here/App/GitAtlas.xcodeproj" -scheme GitAtlas -configuration Release -destination 'generic/platform=macOS' \
  -archivePath "$work/GitAtlas.xcarchive" -derivedDataPath "$work/derived" DEVELOPMENT_TEAM="$team" GIT_ATLAS_COMMIT="$commit" \
  -allowProvisioningUpdates archive
cat > "$work/export.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>method</key><string>developer-id</string>
<key>teamID</key><string>$team</string>
<key>signingStyle</key><string>automatic</string>
</dict></plist>
PLIST
echo "Signing with the Developer ID"
run xcodebuild -exportArchive -archivePath "$work/GitAtlas.xcarchive" -exportPath "$work/export" -exportOptionsPlist "$work/export.plist" -allowProvisioningUpdates
app="$work/export/GitAtlas.app"

# What Apple would refuse, or what must not ship.
codesign --verify --strict --deep "$app" || fail "The signature does not verify."
for part in "$app" "$app"/Contents/PlugIns/*.appex; do
  signed="$(codesign -dvv "$part" 2>&1)"
  grep -q '^Authority=Developer ID Application' <<< "$signed" || fail "$(basename "$part") is not signed with a Developer ID."
  grep -q 'flags=0x[0-9a-f]*(.*runtime' <<< "$signed" || fail "$(basename "$part") lacks the hardened runtime."
  if codesign -d --entitlements - --xml "$part" 2> /dev/null | grep -q 'get-task-allow'; then fail "$(basename "$part") lets a debugger attach."; fi
done

version="$(defaults read "$app/Contents/Info" CFBundleShortVersionString)"
number="$(defaults read "$app/Contents/Info" CFBundleVersion)"
channel="$(tr -d '[:space:]' < "$here/release-channel")"
# The same suffix as the release's tag (.github/scripts/release-version.sh).
[ "$channel" = stable ] || version="$version-$channel.$number"
name="GitAtlas-$version"

if [ "$notarize" = yes ]; then
  ditto -c -k --keepParent "$app" "$work/submit.zip"
  echo "Waiting for Apple's notary service"
  xcrun notarytool submit "$work/submit.zip" --keychain-profile "$profile" --wait --output-format json > "$work/notary.json" || true
  status="$(plutil -extract status raw -o - "$work/notary.json" 2> /dev/null || true)"
  if [ "$status" != Accepted ]; then
    id="$(plutil -extract id raw -o - "$work/notary.json" 2> /dev/null || true)"
    [ -z "$id" ] || xcrun notarytool log "$id" --keychain-profile "$profile" >&2 || true
    fail "Apple did not accept the build (${status:-no answer})."
  fi
  run xcrun stapler staple "$app"
  run xcrun stapler validate "$app"
  # What a Mac that downloads it asks before opening it.
  run spctl --assess --type execute "$app"
else
  name="$name-unnotarized"
fi

mkdir -p "$here/dist"
zip="$here/dist/$name.zip"
rm -f "$zip"
ditto -c -k --keepParent "$app" "$zip"
echo "Packed $zip"
echo "SHA-256 $(shasum -a 256 "$zip" | cut -d' ' -f1)"
if [ "$notarize" = yes ]; then
  echo "To offer it, attach it to the release and have the Downloads page built again:"
  echo "  gh release upload macos-v$version \"$zip\""
  echo "  gh workflow run pages.yml"
fi

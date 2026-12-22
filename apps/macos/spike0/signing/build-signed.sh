#!/bin/zsh
# Spike 0, signing: builds SigningSpike on one team with automatic signing and prints what the build carries.
# Usage: TEAM_ID=<10 characters> ./build-signed.sh <stage> [out folder]
#   stage: base (no capability) | group (group.* app group) | teamgroup (team prefixed app group) | ts (group + time sensitive)
# Xcode creates the certificate, App IDs and profiles on that team, so this registers things on the Apple account.
set -u
cd "$(dirname "$0")"
STAGE=${1:?stage: base, group, teamgroup or ts}; OUT=${2:-/tmp/signing-spike}; : ${TEAM_ID:?set TEAM_ID to the team to sign with}
mkdir -p "$OUT"; APP=$OUT/sym/Debug/SigningSpike.app
xcodebuild -project Signing.xcodeproj -scheme SigningSpike -configuration Debug SYMROOT="$OUT/sym" OBJROOT="$OUT/obj" \
  DEVELOPMENT_TEAM="$TEAM_ID" SIGNING_STAGE="$STAGE" -allowProvisioningUpdates -allowProvisioningDeviceRegistration build > "$OUT/build-$STAGE.log" 2>&1
code=$?; echo "stage $STAGE: xcodebuild exit $code"
sed "s/$TEAM_ID/<TEAM>/g" "$OUT/build-$STAGE.log" | grep -E "error:|BUILD (SUCCEEDED|FAILED)" | sed -E "s/'[^']*@[^']*'/'<account>'/g" | sort -u | head -8
[[ $code == 0 ]] || exit $code
echo "--- entitlements of the app"; codesign -d --entitlements - "$APP" 2>/dev/null | sed "s/$TEAM_ID/<TEAM>/g" | grep -E "Key|\[(String|Bool|Array)\]|^\s+\[" | head -12
echo "--- entitlements the profile allows"; security cms -D -i "$APP/Contents/embedded.provisionprofile" 2>/dev/null | plutil -extract Entitlements xml1 -o - - 2>/dev/null | sed "s/$TEAM_ID/<TEAM>/g" | grep -E "key|string|true|false" | head -14

# Research: what a macOS 27.3 app can do

Checked on 2026-12-16 on the machine the app is built for. Every claim below says how it was checked.
"Verified" means read in the SDK or an Apple page, or seen running here. "Not verified" means it is
drawn from documentation only. Spike 0 ran on the same day: its measurements sit in each section and are listed in
the last one. Its code is in `spike0/` at the repository root.

## Environment

| Item | Value | How |
| --- | --- | --- |
| macOS | 27.3 | `sw_vers` |
| Xcode | 27.3 (27C47), SDK `MacOSX27.3.sdk` | `xcodebuild -version` |
| Swift | 6.4.4 | `swift --version` |
| git | 2.56.1 | `git --version` |
| Display, lid open | 14-inch MacBook Pro, 1800 x 1169 pt, notch | `spikes/geom.swift` |
| Display, docked | lid closed, two external displays, no notch screen, `safeAreaInsets.top` 0 on both, the AW3423DWF is the main display | `spikes/geom.swift`, `AppleClamshellState` |
| Display, lid open, docked | the built-in (1800 x 1169 pt at (0,0)) is the main display, `safeAreaInsets.top` 38, notch 220 pt wide, menu bar 39 pt. The AW3423DWF (3440 x 1440) and the LG UltraFine (1692 x 3008, rotated) sit at negative offsets. The main display is not fixed: it is the built-in with the lid open and the AW3423DWF with it closed | `spike0/notch-pointer` log, `system_profiler SPDisplaysDataType` |
| Code signing identities | 0 valid before the signing spike, 1 Apple Development certificate after it | `security find-identity -v -p codesigning` |
| Xcode accounts | two teams: the company team (paid) and a personal team that Xcode lists as a free Personal Team. Its profiles were valid for 365 days and allowed time sensitive, and Anørak says he has a paid private account, so the label may be stale; not settled. 1 signing identity since the signing spike | Xcode user data, profiles, `security find-identity` |

Notch geometry measured with `spikes/geom.swift`: `safeAreaInsets.top` is 38, `auxiliaryTopLeftArea` is
790 x 38 and `auxiliaryTopRightArea` is 790 x 38 (x 1010 to 1800), so the camera housing is 220 x 38 pt, centred.
The menu bar window is 39 pt high. `NSStatusBar.system.thickness` is 22.

## Verdict per feature

| Feature | Verdict | Why |
| --- | --- | --- |
| UI in the notch area | Possible, custom window, no public API | Section 1 |
| Live Activities from a Mac app | Possible from macOS 27.3, seen in the menu bar on a notch MacBook and on a display without a notch | Section 2 |
| Widgets on the desktop | Possible | Section 3 |
| Controls in Control Center and the menu bar | Possible, optional | Section 3 |
| Notifications incl. time sensitive | Possible, time sensitive needs the capability | Section 4 |
| Menu bar item and login item | Possible | Section 5 |
| Rebase, merge, push state from git | Possible, one part is best effort | Section 6 |
| PR, review and CI data from GitHub | Possible, three gaps against PR Overview | Section 7 |
| Push notifications from GitHub | Not possible for this app | Section 4 |
| Following the editor window in front | Needs Accessibility permission, left out of v1 | Section 1 |
| Sign in with the VS Code GitHub session | Not possible | Section 7 |

## 1. The notch UI is a custom window

Apple has no API that puts content in the notch. A Mac app can read where the notch is
(`NSScreen.safeAreaInsets`, `auxiliaryTopLeftArea`, `auxiliaryTopRightArea`) and draw its own window there.
BoringNotch (version 2.7.3, installed here; its Info.plist and entitlements show a sandboxed `LSUIElement` app with
minimum macOS 14.0; the project is GPL-3.0) does exactly that.

Verified by running `spikes/panel.swift`: a borderless, non-activating `NSPanel` at level
`mainMenu + 3` (27), with `canJoinAllSpaces`, `fullScreenAuxiliary`, `stationary` and `ignoresCycle`, in an
accessory app, 340 x 38 pt at the top centre. The window server lists it at layer 27, above the `Menubar`
window at layer 24, and a screenshot shows it covering the notch zone.

Consequences, all design decisions in the boards:

- The panel covers menu bar space next to the notch while it is open or compact. Menu bar items of other apps
  under it become unreachable for that time. The compact form adds 64 pt each side; the open form is 680 pt wide.
- The 220 pt in the middle must stay empty, because the camera sits there. All content goes into the flanks.
- Displays without a notch: `safeAreaInsets.top` measured as 0 on two external displays (spike 0, docked). Those
  displays have no camera housing. A docked Mac with the lid closed has no notch screen at all. Anørak's decision
  (PLAN.md, decision 7): the notch UI always lives on the main display, over the hardware notch if there is one and as an
  artificial notch if not, with an option for it.

Spike 0, pointer events (`spike0/notch-pointer`, `bundle-pointer.sh`): an app with a borderless non-activating panel
at level mainMenu + 3 (340 x 38 pt at the top centre of the main display, a stand-in because no notch screen was
available), logging enter, exit, move and click through an `NSTrackingArea` and global mouse monitors. A real pointer,
moved by a UI driver that has its own Accessibility permission (`AXIsProcessTrusted()` is false for a shell
and for the spike itself), gave:

| Question | Result |
| --- | --- |
| Enter and exit on the panel? | Yes, every time, also after a second entry. |
| Move? | Yes. Several warps in a row coalesce into one event. |
| Click? | Yes, one `mouseDown` arrived, and the frontmost app was still Finder at that moment, so the click did not take focus. Run as a regular app (the driver can only grant regular apps), so the accessory case was not clicked. |
| Global mouse monitors without Accessibility? | Yes. `mouseMoved` and `leftMouseDown` arrived for all activity on both displays (the second display has negative x), with the spike not trusted. |
| Over another app's full screen window? | Yes. A Finder window in full screen on the main display: the panel stayed visible above it and got enter and exit there. |

Same spike on the real notch, lid open, 2026-12-16 (the panel sits over the notch of the built-in display, the pointer
is the same UI driver's, and the spike logs display indexes only, no coordinates of the user's own pointer):

| Question | Result |
| --- | --- |
| Geometry | `safeAreaInsets.top` 38 pt, the notch is 220 pt wide (frame width minus `auxiliaryTopLeftArea` and `auxiliaryTopRightArea`), the menu bar is 39 pt (`frame.maxY - visibleFrame.maxY`). A 340 x 38 pt panel at the top centre reports itself visible, and a screenshot shows its blue flanks on both sides of the black notch. |
| Enter, move, exit, click at the centre of the notch? | Yes. Enter at (171, 20) of the 340 x 38 panel, a move, exit, a second enter, a click, exit. The frontmost app stayed Finder at the click. |
| Does the panel stay on the notch display with two other displays attached? | Yes. Three displays, the panel stayed on the built-in. |
| Global monitors? | Moves and clicks arrived from all three displays without the spike being trusted for Accessibility. After the access prompt of this run `AXIsProcessTrusted()` read true for the spike, so the first runs' false was the earlier state. Nothing here depends on it. |

The spike places its panel by the main display rule and again on every `didChangeScreenParametersNotification`, and
logs each display set. Lid and plug test, same day, Anørak closed and opened the lid and unplugged and plugged in
external displays while it ran:

| Event | Display set the app saw | What the panel did |
| --- | --- | --- |
| Lid closed | 2 displays, the AW3423DWF is main at (0,0), the LG is listed at 1440 x 2560 (1692 x 3008 with the lid open) | Moved to the AW as an artificial notch, 340 x 30 pt, the height of that display's 30 pt menu bar. |
| Lid opened | 3 displays, the built-in is main again | Back over the hardware notch. |
| External displays unplugged | 3, then 2 (the built-in and an external listed at 1920 x 1080, not identified), then 1, all within 0.4 s. One display only for about 9 s | Stayed over the hardware notch. |
| Plugged in again | 1, then 2 for about 2 s with the AW3423DWF as main and the built-in second at 1512 x 982 with a top inset of 32, then 3 with the built-in main | On the AW as an artificial notch for about 2 s, then back over the hardware notch. |

What it shows:

- `isVisible` was true after every change, and `setFrame` plus `orderFrontRegardless` was enough. The panel was never
  recreated.
- One real change fires the notification two or more times, 0.5 to 5 s apart, with the same display set.
- While displays come back, the main display can flip to an external one for about 2 s and then flip back. Following
  it at once makes the notch jump to the external display and back.
- The notch height in points follows the scaled mode: 38 pt at 1800 x 1169, 32 pt at 1512 x 982 (64 physical pixels
  both times). External displays also change mode with the lid (the LG above). Nothing about a display can be cached.
- The artificial notch on an external main display was already covered by the first pointer run (a stand-in panel on
  the AW3423DWF with a real pointer: enter, exit, move, click).

A second run on 2026-12-16 covered the accessory app (no Dock icon) on the real notch, with the spike running for 5 minutes. It logged 9 clicks on the panel, and each one left the frontmost app as it was (Finder, Firefox and another utility in turn), so a click on the notch does not take focus, also after the displays were unplugged and plugged in again. The same run saw the panel reported as covered twice, for about 10 s each, while Mission Control was open. It got no pointer events during those periods and was visible and uncovered again afterwards. The log keeps only a display number for global clicks, so it cannot say whether a click in Mission Control landed on the bar's position. In the same run the displays went from 3 to 2 to 1 and back, and with the external ultrawide as main the built-in display was non-main, with a 32 pt notch in the scaled 1512 x 982 mode. That matches the earlier findings. The run used the `notch` mode, so the panel stayed on the built-in display. In the `main` mode of decision 7 it would have followed the main display.

Stage Manager was not tested, because it could not be turned on on this Mac. I looked at the system without changing it: `GloballyEnabled` is 0 and `GloballyEnabledEver` is 1, so it was on once. The managed preferences hold only FileVault and screen saver payloads, with nothing about window management or restrictions, although the Mac is enrolled in an MDM. The displays share one Space (`spans-displays` is 1) and AeroSpace is running. I did not find which of these stops it. Not tested: a display set to mirror.

Sources: `NSScreen.safeAreaInsets` https://developer.apple.com/documentation/appkit/nsscreen/safeareainsets ,
`spikes/geom.swift`, `spikes/panel.swift`.

## 2. Live Activities on a Mac

Verified in the SDK. `ActivityKit.framework` ships `arm64e-apple-macos.swiftinterface` with
`Activity.request(attributes:content:pushType:)`, `update`, `end`, `activities`, `pushToStartToken` and
`ActivityAuthorizationInfo`, all `@available(macOS 27.3, ...)`. The older `contentState` variants are marked
`macOS, unavailable`. Errors include `unentitled`, `unsupportedTarget` and `visibility`. WidgetKit has
`ActivityConfiguration`, `DynamicIsland` and `ActivityFamily` (small, medium) for macOS 27.3, and AppIntents has
`LiveActivityIntent`.

Verified on the Apple page "Developing a WidgetKit strategy": on a Mac, Live Activities appear in the menu bar,
or at the top edge of the display on a Mac with a Dynamic Island. A Mac mirrors activities from a nearby iPhone.
From macOS 27.3 a Mac app can create its own, and a macOS only app uses ActivityKit. The app must provide
minimal, compact and expanded presentations. MacRumors (2026-11-04) says the same: 27.3 brings the menu bar
presentation to Macs without a Dynamic Island, and the new touch OLED MacBook Pro has one.

Rules from the documentation (written for iOS, assumed to carry over):

- A widget extension with an `ActivityConfiguration` is required. The activity view cannot use the network or
  location.
- An activity should not run longer than eight hours (HIG). Data is limited to 4 KB.
- Starting needs the app in the foreground, except from a `LiveActivityIntent`. Updating and ending work from
  the background.
- Updates by push need an APNs server. Not planned: the app updates its own activities locally.

The macOS 27.3 release notes list a fix for apps that post input with CoreGraphics and then do not show a live
activity properly. The app does not post input events.

Spike 0 results (`spike0/live-activity`; `build.sh` builds, signs and installs it). A minimal app built with `swiftc`
for macOS 27.3, ad hoc signed, no team, no entitlement on the app, plus a widget extension with one
`ActivityConfiguration`. Seen running on the docked Mac, which has no notch:

| Question | Result |
| --- | --- |
| Can an accessory (`LSUIElement`) app start an activity? | Yes, while it has a visible window or panel. With no visible window the request fails with `visibility` ("Target is not foreground"), for an accessory and for a regular app. A regular app with a window succeeded while `NSApp.isActive` was false, so foreground means a visible window, not activation. The borderless panel at level mainMenu + 3 counts. |
| Update and end from the background? | Yes. The window was hidden at 4 s. The update at 7.5 s showed in the menu bar (2/5 became 3/5) and the end at 11.7 s removed it. |
| Where is it drawn? | In the menu bar, on the right, left of the status items, as a compact pill with the icon and the text of the compact presentation. On the notch MacBook (lid open, signed build installed in `~/Applications`) it is the same pill among the status items to the right of the notch, right of the flank my test panel covered, not under the notch. The other two displays were not checked. |
| Is the widget extension needed? | The request succeeds without one (an installed app with no extension). Whether anything is drawn without it was not checked. |
| What does the extension need? | The entitlement `com.apple.security.app-sandbox`. Without it chronod logs "Extension is not entitled to run in the App Sandbox" and the menu bar showed nothing. With it the pill appeared. |
| Is `NSSupportsLiveActivities` needed? | The error text asks for it (`unsupportedTarget`, "Target does not include NSSupportsLiveActivities plist key"). Every run had the key set, so whether it is strictly required was not tested. |
| Does it matter where the app is? | Yes. The request works only while a copy of the bundle is installed in an Applications folder and registered with LaunchServices. A fresh bundle id run from a temporary folder fails with `unsupportedTarget` although the key is set and the extension is embedded. The same bundle id run from the temporary folder worked while the installed copy existed and failed again once that copy was removed and unregistered. The error text misleads. A run from Xcode's DerivedData was not tested. |
| Do activities end with the app? | No. The system kept five of them after the process exited and `Activity.activities` listed them on the next launch. The limit is five per app (`targetMaximumExceeded`). The app has to end or adopt its activities on launch. |
| Does it need signing? | Not for local runs. An app group, the time sensitive capability and distribution need a profile, which was not tried. |
| Does a 27.0 deployment target work? | At compile level. At 27.0 `Activity`, `Activity.request` and `ActivityContent` are errors ("only available in macOS 27.3 or newer") unless guarded. A guarded call, and a widget bundle with a plain widget plus `if #available(macOS 27.3, *) { Live() }` on an `@available(macOS 27.3, *)` widget, typecheck at 27.0. An `ActivityAttributes` type compiled at 27.0 without a guard. Running on 27.0 to 27.2 cannot be tested here. |

Not verified: whether the plist key is strictly required, a build and run from Xcode, whether the activity also
appears on the other displays, and delivery of a time sensitive notification. The app draws its own activity in the
notch panel and offers the system one as an option.

Sources: SDK `ActivityKit.framework/Modules/ActivityKit.swiftmodule/arm64e-apple-macos.swiftinterface`,
https://developer.apple.com/documentation/widgetkit/developing-a-widgetkit-strategy ,
https://developer.apple.com/documentation/activitykit/activity ,
https://developer.apple.com/design/human-interface-guidelines/live-activities ,
https://developer.apple.com/documentation/bundleresources/information-property-list/nssupportsliveactivities ,
https://developer.apple.com/documentation/macos-release-notes/macos-27_3-release-notes ,
https://www.macrumors.com/2026/11/04/macos-27-3-live-activities-in-menu-bar/ .

## 3. Widgets and controls

Verified in the SDK: `WidgetFamily` has systemSmall, systemMedium and systemLarge (macOS 11), systemExtraLarge
(macOS 14) and systemExtraLargePortrait (macOS 27.0). The accessory families are unavailable on macOS.
`AppIntentControlConfiguration` and `StaticControlConfiguration` are macOS 26.0.

Verified on the Apple pages:

- A systemSmall widget on a Mac uses the accented rendering mode (older macOS: fullColor or vibrant). The boards
  show full colour and accented. `widgetAccentable` marks what takes the tint.
- On a Mac, controls can sit in Control Center and in the menu bar.
- Reload budget: about 40 to 70 reloads per day for a widget people look at often, entries not closer than a few
  minutes. A reload from the app does not count while the containing app is in the foreground. The app is
  an accessory app and mostly in the background, so it counts. Widgets are slow on purpose, and the notch and
  notifications carry anything urgent.
- Apple's own widget extensions (Stocks, Clock, Reminders) carry `com.apple.security.app-sandbox`
  (`codesign -d --entitlements`), so the widget extension is sandboxed.
- App groups: a sandboxed and a non sandboxed app of one team can share a group container on macOS. Measured
  (section 9): it works with the team prefixed id.

So the main app is not sandboxed (it runs `git`, watches folders, reads `~/.config`), and it writes a small JSON
snapshot into the app group. The sandboxed extension only reads it.

Sources: SDK `WidgetKit.framework` swiftinterface,
https://developer.apple.com/documentation/widgetkit/keeping-a-widget-up-to-date ,
https://developer.apple.com/documentation/widgetkit/widgetcenter ,
https://developer.apple.com/design/human-interface-guidelines/widgets ,
https://developer.apple.com/documentation/xcode/configuring-app-groups .

## 4. Notifications

Verified in the SDK and on the Apple pages: `UNUserNotificationCenter` (macOS 10.14), categories and actions,
`UNNotificationInterruptionLevel` with `timeSensitive` (macOS 12), `threadIdentifier` for grouping, notification
content extensions (macOS 11), provisional authorization.

- Time sensitive needs the capability `com.apple.developer.usernotifications.time-sensitive`. Three expired
  iOS profiles of the company team in Xcode's user data carry it. A personal team's profile allowed
  it (section 9). Without it the conflict notice goes out as active.
- GitHub has no push channel for a third party app, so review requested, checks failed and merged come from
  polling (`GET /notifications`, conditional requests with ETag, about every 60 seconds).

Sources: https://developer.apple.com/documentation/usernotifications/unnotificationinterruptionlevel ,
https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications .

## 5. Menu bar item and login item

Verified on the Apple pages: `MenuBarExtra` (macOS 13) with a window style, `LSUIElement` for an app without a
Dock icon, `SMAppService` (macOS 13) to register the app as a login item. The menu bar item is the way back
into the window and the home of the app on displays without a notch.

Sources: https://developer.apple.com/documentation/swiftui/menubarextra ,
https://developer.apple.com/documentation/servicemanagement/smappservice .

## 6. What git tells the app

Verified on a scratch repository with a rebase that stops on a conflict:

- `.git/rebase-merge/` holds `msgnum` (1), `end` (2), `stopped-sha`, `head-name` and `onto`. That gives
  "step 2 of 4", the stopped commit and the branch being rebased.
- `git status --porcelain=v2 --branch` lists `u UU ...` entries for the files in conflict and a detached head.
- Git Atlas already reads `rebase-merge`, `rebase-apply`, `MERGE_HEAD`, `CHERRY_PICK_HEAD` and `REVERT_HEAD`
  (`git-atlas/src/host/git/read-operation.ts`), the status with `status --porcelain=v2 -z --branch
  --untracked-files=all` and the log arguments in `git-atlas/src/core/git/log-args.ts`. The Swift core ports these.
- A push started by the app: parse the progress lines of `git push --progress` (not run against a real remote
  here, by rule). A push started elsewhere: `ps -axo pid,etime,command` lists same-user git processes (checked: it
  lists `git fsmonitor--daemon`). Best effort, no percentage.
- File changes: FSEvents on `.git` and the work tree, measured in spike 0 (table below).

Spike 0, FSEvents (`spike0/fsevents`): a synthetic repository of 30,000 files, `gc.auto=0` and
`core.fsmonitor=false`, file events with no defer.

| Action | First event | Events |
| --- | --- | --- |
| Edit or create a work tree file | 10 to 14 ms | 1 |
| `git add` | 34 to 40 ms | 7 (index, `index.lock`, objects) |
| `git commit` | 61 ms | 26 (lock files, `COMMIT_EDITMSG`, `HEAD`, index, logs) |
| `git checkout -b` | not recorded | 15 |
| Branch switch that rewrites 500 files | not recorded | about 2,990 in one second (1,490 in `.git`, 1,500 in the tree) |
| `git status` | not recorded | `index.lock` events, which would feed back into the watcher |
| `git status` with `GIT_OPTIONAL_LOCKS=0`, and `git log` | none | 0 |

A stream latency of 0.05 s and of 0.3 s gave the same first event times. Consequences: watch `HEAD`, `index`,
`refs`, `packed-refs`, `rebase-merge`, `rebase-apply` and the `*_HEAD` files plus the work tree, ignore
`.git/objects` and `*.lock`, debounce with a trailing window of about 200 ms, and run the app's own reads with
`GIT_OPTIONAL_LOCKS=0` so that reading never causes events. Without `gc.auto=0` the first big commit also
stirred `.git/objects`.

## 7. What GitHub tells the app (from PR Overview's code)

Read in `pr-overview/src/core/github/`:

- `search-queries.ts`: GraphQL `search(type: ISSUE)` for `is:pr is:open ... author:@me` and
  `review-requested:@me` (without drafts), five repositories per query, with `reviewDecision`, `mergeable`,
  `reviewRequests` and `statusCheckRollup { state contexts { checkRunCountsByState statusContextCountsByState } }`.
- `notifications.ts`: REST `GET /notifications?all=true&is_done=false`.
- `endpoints.ts`: github.com, `<tenant>.ghe.com` mapped to `api.<tenant>.ghe.com`, Enterprise Server under `/api/v3`.
- `core/format/pr-state.ts` (draft, changes requested, approved, waiting, open), `core/model/attention.ts`
  (what needs you) and `core/model/news.ts` (what changed since the last look) are plain logic and port as they are.

Gaps for the native app, each confirmed by reading that only open pull requests are fetched:

1. Merged. A pull request that leaves the open list must be looked up once to tell merged from closed.
2. Per check detail. The rollup gives counts; names, states and times need
   `contexts(first: N) { ... on CheckRun { name status conclusion startedAt completedAt } }`.
3. Checks for a branch without a pull request (the push activity) need the check runs of the head commit.
4. Authentication. The VS Code sessions are not available. Options: device flow with an OAuth app registered in
   the organisation, a personal access token in the Keychain, or `gh auth token` as a convenience. SAML
   authorised tokens are needed on the organisation's tenant. Decided on 2026-12-16, later: the app asks for a
   dedicated token and keeps it in the Keychain (see PLAN.md), so no OAuth app is needed for v1. A token cannot be
   entered by anyone but Anørak, so `spike0/github-auth/check-token.sh` is his to run: it reads the token without
   echo and prints only the status of `GET /user`, `GET /notifications` and a GraphQL query, the scopes, the SAML
   header `x-github-sso` and the poll interval, never the token or a body. Its mechanics were checked with an invalid
   token (three 401s). Run by Anørak on 2026-12-16 against github.com with a classic token (scopes `repo` and
   `read:org` among others): `GET /user`, `GET /notifications` and the GraphQL query all returned 200, the rate limit
   is 5000 an hour, the notifications poll interval is 60 s, and there was no `x-github-sso` header. So a classic
   token with `repo` and `read:org` is enough for everything the app reads. The run against the organisation's
   tenant failed before sending anything: he gave a URL and the script built `api.https` as the host. The script now
   cuts a URL down to its host. The second run, on the tenant, also on 2026-12-16 with a classic token (scopes `repo` and
   `project`, no `read:org`): all three calls returned 200, rate limit 5000 an hour, poll interval 60 s, no `x-github-sso`
   header, so that token needs no SAML step. The tenant's responses carry `github-authentication-token-expiration`, which
   the sign in view can show.
   From documentation only, for the device flow that is now parked: it is documented for github.com and Enterprise
   Server, and one third party guide says a GHE.com tenant needs its own OAuth app registered on the tenant and serves
   OAuth from the tenant subdomain. GitHub's own pages found did not show the device flow URLs on a `<tenant>.ghe.com`
   host, so they are an assumption until tried.

Sources for that note: https://docs.github.com/en/enterprise-cloud@latest/admin/data-residency/feature-overview-for-github-enterprise-cloud-with-data-residency ,
https://developers.apideck.com/apis/issue-tracking/github-enterprise-cloud/connection .

## 8. Reference apps

- BoringNotch (TheBoredTeam/boring.notch): the installed app was inspected (Info.plist, entitlements, behaviour). Its
  source was not read, and none of it is copied.
- NotchNook, for the interaction style. Also seen in search results: NotchNest, NotchThings, MewNotch.
- "NotchHook" in the request was NotchNook, confirmed by Anørak on 2026-12-16.

## 9. Signing, measured on the personal team

`spike0/signing` is a small Xcode project (app plus widget extension, automatic signing). `build-signed.sh <stage>`
builds it on one team and prints what the build carries. Run on 2026-12-16 on the personal team only (see the Environment table for what Xcode calls it).

| Question | Result |
| --- | --- |
| Does Xcode sign a personal team build? | Yes, once the Apple ID was signed in again and the latest Program License Agreement was accepted in the developer account (each blocked one try). Valid identities went from 0 to 1 (an Apple Development certificate). Xcode wrote a "Mac Team Provisioning Profile" valid for 365 days for the app, and a wildcard one for the extension. A build with no capability needs no profile. |
| App group in the `group.*` style? | Not obtained with this setup. The app's profile never listed `com.apple.security.application-groups` (also after declaring the capability in the project), Xcode kept a wildcard profile for the extension, the system log said "Unsatisfied entitlements: com.apple.security.application-groups", and the app could not write into that container. Whether the cause is the account type or how Xcode treats macOS app groups was not isolated. It does not matter for the design, the team prefixed id works. |
| App group with the team prefix (`<TEAM>.dev...`)? | Works, with no profile. The non sandboxed app wrote a file into the container, the sandboxed extension read it and showed it in the Live Activity pill (the text `app9` on screen). This is the route for the widget snapshot. |
| Time sensitive entitlement? | The profile allowed `com.apple.developer.usernotifications.time-sensitive` and the running app carried it. Delivery as a time sensitive notification was not tried, it needs the notification permission prompt. |
| Live Activity with a real signature? | Same as ad hoc: `unsupportedTarget` from the build folder, works once the app is installed in `~/Applications`. An Xcode run from DerivedData is the build folder case, so a dev build needs an install step. |
| Traps | A Debug build keeps the code in `<name>.debug.dylib` next to a stub executable. The extension process stays resident after a run and keeps the old code, so a changed extension shows old behaviour until that process is gone. The first build of one stage failed once with "Build input file cannot be found" for a profile and passed on a repeat. |

What exists now because of this: one Apple Development certificate in the login keychain and two profiles in Xcode's
user data. The App IDs for `dev.gitatlas.spike0.signing` and `.widgets` and the registration of this Mac as a device
are what Xcode normally does for such a build; the developer portal was not looked at. Not tested: the company team,
Developer ID signing and notarisation, and a profile for a distributed app.

## 10. Copilot commit messages from a native app

What the extension does (read in its code, `src/host/copilot`, `src/core/copilot`): it asks VS Code for a chat model with
`vscode.lm.selectChatModels({ vendor: 'copilot' })`, shows what will be sent and asks (unless he switched that off), sends one
prompt, and cleans the reply. The prompt is the rules, the branch, the last 12 commit subjects, the staged files and their diff
(48,000 characters at most, 6,000 per file, fewer when the model's input is small). Lock files and files that may hold secrets
are left out and named in the consent text. Amend diffs against the parent of HEAD and includes the old message. Three settings:
`commitMessage.enabled`, `commitMessage.confirmBeforeSending`, `commitMessage.model` (a model family, empty means the first
model offered). A native app has no `vscode.lm`, so only the model call needs a new route.

Routes, as far as I could establish on 2026-12-16:

- **GitHub Models REST API**: the docs page says it was retired on 30 July 2026 and is no longer available. Not an option.
- **Copilot SDK**: documented by GitHub, with TypeScript, Python, Go, .NET, Java and Rust, no Swift. It runs the Copilot runtime
  as a child process over stdio. Sign in is the user's `copilot login`, an environment token, or an OAuth app's user token
  (`gho_`, `ghu_` or a fine grained token; classic `ghp_` tokens are not accepted). The pages I read do not say whether it is
  generally available or in preview.
- **Copilot CLI as a subprocess**: `/opt/homebrew/bin/copilot`, version 1.0.106, is installed on this Mac. `copilot -p "<prompt>" -s`
  runs one prompt and prints only the answer, with `--model`, `--available-tools` (restrict the tools) and `--output-format`.
  It signs in with its own stored login or with `COPILOT_GITHUB_TOKEN`, `GH_TOKEN` or `GITHUB_TOKEN` (a fine grained token with
  the Copilot Requests permission; the classic token the app keeps now is not accepted). `GH_HOST` or `COPILOT_GH_HOST` point it
  at a data residency host. It is a full agent: `~/.copilot` holds `session-state`, `logs`, memory and `command-history-state.json`,
  and `COPILOT_HOME` moves all of that.
- **No direct route**: the docs offer no raw chat endpoint for a third party app that uses the Copilot subscription.

Trial runs on 2026-12-16 (four short prompts with invented text, in an empty folder; no real diff was sent):
- `copilot -p "<prompt>" -s` answers in 4 to 5 s and prints the reply and a blank line. An unknown `--model` fails with exit 1
  and `Error: Model "..." from --model flag is not available.` on stderr.
- An empty `--available-tools` does not switch tools off: the model still listed `bash`, `view`, `web_fetch` and others. With
  `--available-tools=get_context_remaining` and `--deny-tool` for `shell`, `write`, `read`, `url` and `memory`, the model reported none.
- Every run saves a session under `$COPILOT_HOME/session-state/<id>`; the prompt text is in its `events.jsonl` and `workspace.yaml`.
  The run also touched `config.json`. With `COPILOT_HOME` pointing at a throwaway folder the login still worked (it is not kept
  there), so one such folder per run, deleted afterwards, leaves nothing of the prompt behind.
- Flags that fit a text only run: `-s --no-ask-user --no-custom-instructions --no-auto-update --no-color --disable-builtin-mcps
  --disable-client-telemetry`, run in an empty folder so no repository file is in reach.
- An invalid `COPILOT_GITHUB_TOKEN` did not make a run fail (it still answered), so the message for a missing login is unknown.
- It is installed here as the Homebrew cask `copilot-cli`.

Not established: the model names the CLI offers him; the cost of a run in AI credits; what a diff sent this way is subject to
besides the Copilot terms; how it behaves on a host other than github.com. Sources:
`copilot --help` and `copilot help environment` on this Mac, and the pages of docs.github.com on the Copilot SDK, the Copilot CLI
and GitHub Models, read on 2026-12-16 by a page reader whose report I took at its word where the pages were short.

## 11. Signing in with SSO, an OAuth app or a GitHub App (read 2026-12-16, from GitHub's documentation)

Why: Anørak asked to sign in to GitHub Enterprise with SSO and/or a GitHub App, after the token route of section 7 was built.

- **Today.** A token in the Keychain. A classic token has to be authorised for SAML single sign-on for each organisation after it is
  created (a one time step on GitHub's token page, kept until an owner revokes it, the member leaves, or the token's scopes change).
  The client already detects the `x-github-sso` header and the SAML wording, and the pull request list says that some organisations
  need the token authorised. His tenant token passed all three calls with no SSO header.
- **Device flow** (GitHub App or OAuth app): `POST /login/device/code` with the client id, then polling `POST /login/oauth/access_token`
  with the device code. No client secret anywhere; device flow has to be switched on in the app's settings; the code is good for 15 minutes;
  a user can submit 50 codes an hour per app. For a GitHub App a refresh token comes with the access token (`scope=offline_access` forces
  expiring tokens). The pages name `github.com` and Enterprise Server hosts; none of the pages read says where these paths live on a
  `<tenant>.ghe.com` host (the same paths on the tenant's web host is an assumption).
- **Web application flow**: the token exchange lists `client_secret` as required, also when PKCE was sent (PKCE with S256 has been supported
  since July 2025 but is not enforced, and the docs say GitHub does not tell public and confidential clients apart). A distributed native
  app cannot keep a secret, so this flow does not fit. The redirect rules for a loopback address or a custom scheme are not in the page.
- **GitHub App user tokens**: they act with what both the app and the user can reach (permissions are set on the app, the scope field
  is always empty), so only repositories where the app is installed. They expire after 8 hours with a refresh token good for about six
  months; refreshing needs no secret when the token came from the device flow. From 5 January 2027 new apps on github.com only issue
  expiring tokens.
- **Notifications**: the REST notifications page says its endpoints "only support authentication using a personal access token
  (classic)" and that the calls need the `notifications` or `repo` scope. By that page a GitHub App user token cannot feed the Inbox, and
  neither can a fine-grained token. OAuth app tokens are not mentioned either way, so they are untested.
- **SAML with apps**: signing in creates a credential authorisation for each organisation where the user has an SSO session; when the
  SSO sessions expire the user has to start new ones and sign in again. The page does not say whether an owner can revoke it.
- **GHE.com tenants**: a dedicated subdomain; the REST and GraphQL address is `https://api.<subdomain>.ghe.com` (the docs' example is
  `api.octocorp.ghe.com`); `https://<subdomain>.ghe.com` for the web is an inference. The pages read say nothing about OAuth apps, GitHub
  Apps or device flow on a tenant.
- **What this means.** Keeping the token route and adding a browser sign in through the device flow needs an OAuth app (or a GitHub App,
  without the Inbox) registered on the host, with device flow enabled, and its client id typed into the app. The token route stays the
  fallback. What to try on his tenant before building: whether the policy lets him register an OAuth app, and whether a device flow
  token from it reads `/notifications`.

Sources: docs.github.com pages "Generating a user access token for a GitHub App", "Refreshing user access tokens", "Authorizing a
personal access token for use with single sign-on", "SAML and GitHub Apps", "REST API endpoints for activity, notifications" and "About
GitHub Enterprise Cloud with data residency", and the GitHub changelog entry of 14 July 2025 on PKCE.

## Spike 0 status

| # | Item | Status |
| --- | --- | --- |
| 1 | Signing | Done on the personal team, section 9. Xcode signs, one Apple Development certificate exists now. Team prefixed app groups work between the app and the sandboxed extension, `group.*` ones did not get into the profile (cause not isolated), the time sensitive entitlement was allowed. The company team was not touched and stays his call. |
| 2 | Live Activity from a Mac app | Done on a display without a notch and on the notch MacBook, section 2. Open: a build run from Xcode, the other displays. |
| 3 | Notch pointer events | Done on a stand-in panel and on the real notch, lid and hot plug included, section 1. The accessory app's click on the real notch and the panel in Mission Control are done (section 1). Open: Stage Manager (cannot be turned on here), mirroring. |
| 4 | FSEvents | Done, section 6. |
| 5 | GitHub sign in | Token route chosen. On github.com a classic token passed all three calls, no SAML header, 60 s poll interval, section 7. The tenant too, with `repo` and `project` scopes, no SAML header, and an expiry header (section 7). |

### Built on 2026-12-22

- Copilot (section 10): the app runs `copilot -p <prompt> -s` with `--no-ask-user --no-custom-instructions --no-auto-update --no-color
  --disable-builtin-mcps --disable-client-telemetry --available-tools=get_context_remaining` and `--deny-tool` for shell, write, read, url and memory,
  in an empty working folder and with `COPILOT_HOME` in a throwaway folder. One real call with a made-up prompt returned one line with exit 0 and
  nothing on stderr. The model names the tool offers are still not known.
- Device flow (section 11): built as an optional route with an OAuth app client ID; the paths are taken on the host itself (`https://<host>/login/device/code`).
  Not run against a real host.

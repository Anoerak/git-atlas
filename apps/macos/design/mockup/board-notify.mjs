import { menuBar, scene, board, title, ic, avatar, ciIcon } from './desktop.mjs'
import { spec } from './specs.mjs'

const app = `<span class="nf-app">${ic('atlas')}</span>`

// level: time-sensitive | active | passive (the three interruption levels the system knows)
const banner = ({ icon, head, text, meta, actions = [], level, y }) => `<div class="nf" style="top:${y}px"><div class="nf-t">${app}<b>${head}</b><i class="nf-l nf-${level}">${level === 'time-sensitive' ? 'Time sensitive' : level}</i><span class="tx3">${meta}</span></div>
<div class="nf-b">${icon ? `<span class="nf-i">${icon}</span>` : ''}<span>${text}</span></div>
${actions.length ? `<div class="nf-a">${actions.map((a) => `<button>${a}</button>`).join('')}</div>` : ''}</div>`

const rows = [
  ['Rebase stopped on a conflict', 'local repository', 'unmerged paths in status, .git/rebase-merge', 'time sensitive', 'git stops with a conflict'],
  ['Review requested', 'GitHub', 'new item in the review-requested search', 'active', 'first poll that sees it'],
  ['Checks failed', 'GitHub', 'rollup of your pull request turns failing', 'active', 'once per run, when the last check ends'],
  ['Pull request merged', 'GitHub', 'a pull request left the open list and is MERGED', 'passive', 'after the lookup confirms it'],
  ['Push finished', 'local repository', 'exit status of a push started in the app', 'passive', 'only for pushes started here'],
]

export function notifyBoard() {
  const table = `<div class="nf-tb" style="left:36px;top:110px;width:780px">
<div class="nf-th"><span style="width:200px">Notification</span><span style="width:130px">Source</span><span style="flex:1">Detected by</span><span style="width:110px">Level</span></div>
${rows.map((r) => `<div class="nf-tr"><span style="width:200px"><b>${r[0]}</b></span><span style="width:130px" class="tx2">${r[1]}</span><span style="flex:1" class="tx2">${r[2]}</span><span style="width:110px" class="${r[3] === 'time sensitive' ? 'c-changes' : 'tx2'}">${r[3]}</span></div>`).join('')}</div>`
  const rules = `<div class="nf-ru" style="left:36px;top:420px;width:780px"><b>Rules</b>
<span>Grouped by repository, so one repository is one stack in Notification Centre.</span>
<span>Banners offer Open actions only. Aborting a rebase or merging a pull request never sits behind a banner button.</span>
<span>Skipped when you are already looking at it: the notch is open on the same tab, or the app window is in front.</span>
<span>Time sensitive needs the capability on the signing team. Without it the conflict notice goes out as active.</span>
<span>GitHub has no push channel for a third party app, so review, check and merge notices come from a 60 second poll and can lag by that much.</span></div>`
  const banners = [
    banner({ icon: ic('rebase'), head: 'Git Atlas', meta: 'now', level: 'time-sensitive', y: 56, text: '<b>Rebase stopped on a conflict</b><br>feature/rate-limiter in harbor-api. 2 files in conflict at step 2 of 4.', actions: ['Open in VS Code', 'Show in graph'] }),
    banner({ icon: avatar('devon'), head: 'Git Atlas', meta: '21m', level: 'active', y: 206, text: '<b>Devon Tran requested your review</b><br>copper-ui #231: Fix the focus ring on the date picker', actions: ['Open', 'Open on GitHub'] }),
    banner({ icon: ciIcon('failing'), head: 'Git Atlas', meta: '5h', level: 'active', y: 354, text: '<b>Checks failed on #88</b><br>pixel-forge: 1 of 4 failed, sprite-roundtrip.', actions: ['Open checks'] }),
    banner({ icon: ic('merged'), head: 'Git Atlas', meta: '12m', level: 'passive', y: 488, text: '<b>#418 merged into main</b><br>harbor-api: Add device authorization endpoint (RFC 8628)' }),
    banner({ icon: ic('up'), head: 'Git Atlas', meta: 'now', level: 'passive', y: 596, text: '<b>Pushed 2 commits</b><br>feature/rate-limiter to origin' }),
  ].join('')
  const stack = `${spec(36, 640, 360, 'In Notification Centre', 'One stack per repository, so harbor-api shows the rebase, the merge and the push as one group.')}<div class="nf-st" style="left:36px;top:706px"><i class="nf-s2"></i><i class="nf-s1"></i><div class="nf-c"><div class="nf-t">${app}<b>harbor-api</b><span class="tx3">3 notifications</span></div><div class="nf-b"><span><b>Pushed 2 commits</b><br>feature/rate-limiter to origin</span></div></div></div>`
  return board(scene(900, `${menuBar()}${table}${rules}${stack}${banners}${title('Notifications', 'Five events, three interruption levels, grouped by repository', 46)}`))
}

export const NOTIFY_CSS = `
.nf{position:absolute;right:16px;width:360px;border-radius:20px;padding:12px 14px;background:rgba(48,52,62,.86);box-shadow:0 10px 30px rgba(0,0,0,.4),inset 0 0 0 1px rgba(255,255,255,.08);font-size:12.5px}
.nf-t{display:flex;align-items:center;gap:7px;font-size:11.5px;color:rgba(255,255,255,.62)}
.nf-t b{font-weight:600;color:rgba(255,255,255,.8);flex:1}
.nf-app{width:18px;height:18px;border-radius:5px;background:#0a84ff;color:#fff;display:flex;align-items:center;justify-content:center}
.nf-app .ic{width:12px;height:12px}
.nf-b{display:flex;gap:10px;margin-top:6px;line-height:1.35}
.nf-b b{font-weight:600}
.nf-i{width:30px;height:30px;border-radius:50%;background:rgba(255,255,255,.12);display:flex;align-items:center;justify-content:center;flex:none}
.nf-i .av{width:30px;height:30px;line-height:30px;font-size:11px}
.nf-a{display:flex;gap:6px;margin-top:10px;padding-left:40px}
.nf-a button{height:24px;padding:0 10px;border-radius:7px;background:rgba(255,255,255,.16);font-size:11.5px;color:#fff}
.nf-l{font-size:10px;font-style:normal;letter-spacing:.03em;color:rgba(255,255,255,.4)}
.nf-time-sensitive{color:#f0883e}
.nf-tb{position:absolute}
.nf-st{position:absolute;width:360px;height:110px}
.nf-c{position:absolute;left:0;right:0;top:0;border-radius:20px;padding:12px 14px;background:rgba(48,52,62,.92);box-shadow:inset 0 0 0 1px rgba(255,255,255,.08)}
.nf-s1,.nf-s2{position:absolute;display:block;border-radius:20px;background:rgba(48,52,62,.7);height:60px}
.nf-s1{left:10px;right:10px;top:68px;height:30px}
.nf-s2{left:20px;right:20px;top:78px;height:30px;background:rgba(48,52,62,.5)}
.nf-th,.nf-tr{display:flex;gap:12px;align-items:center;height:36px;padding:0 10px;font-size:12.5px;border-bottom:1px solid rgba(255,255,255,.08)}
.nf-th{font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.05em;color:rgba(255,255,255,.55);height:28px}
.nf-ru{position:absolute;display:flex;flex-direction:column;gap:6px;font-size:12.5px;color:rgba(255,255,255,.7);line-height:1.4}
.nf-ru b{color:#fff;margin-bottom:2px}
`

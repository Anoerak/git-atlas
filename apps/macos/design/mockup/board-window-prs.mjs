import { menuBar, scene, board, callout, stIcon, ciIcon, avatar, ic } from './desktop.mjs'
import { win, sbHead, sbItem, sbRepos, chip, search, th } from './window.mjs'
import { PRS, CHECKS, INBOX, AUTHORS } from './data-prs.mjs'

const age = (m) => (m < 60 ? m + 'm' : m < 1440 ? Math.round(m / 60) + 'h' : Math.round(m / 1440) + 'd')
const short = { draft: 'Draft', waiting: 'Waiting', changes: 'Changes', approved: 'Approved', open: 'Open' }

const side = (on) => `${sbHead('Pull requests')}${sbItem('pr', 'Needs you', 4, on === 'need', 'w')}${sbItem('user', 'Mine', 3, on === 'mine')}${sbItem('pr-draft', 'Drafts', 1)}${sbItem('list', 'All open', 7)}
${sbHead('Inbox')}${sbItem('inbox', 'Unread', 4, on === 'inbox', 'b')}${sbItem('bell', 'All notifications', '')}
${sbHead('Repositories')}${sbRepos()}${sbHead('Git')}${sbItem('graph', 'Graph', '', on === 'graph')}${sbItem('changes', 'Changes', 6)}`

const cols = [['', 16], ['#', 40], ['Title', 0], ['Repository', 84], ['', 22], ['Review', 82], ['Checks', 64], ['Updated', 56]]
const pr = (p, sel) => `<div class="rw${sel ? ' sel' : ''}">${stIcon(p.state)}<span class="mono tx3" style="width:40px;font-size:11.5px">${p.n}</span><span class="t">${p.title}</span><span class="tx2" style="width:84px">${p.repo}</span>${avatar(p.who)}<span class="c-${p.state}" style="width:82px">${short[p.state]}</span><span class="k-${p.ci}" style="width:64px;display:flex;align-items:center;gap:5px">${ciIcon(p.ci)}${p.ci === 'none' ? '' : p.ciText.split(' ')[0] + '/' + p.ciText.split(' ')[2]}</span><span class="tx3" style="width:56px;text-align:right">${age(p.min)}</span></div>`
const grp = (t, n, tone) => `<div class="gh">${ic('chev-d')}${t}<i class="${tone || ''}">${n}</i></div>`

function inspector() {
  const p = PRS[0]
  return `<div class="ins"><div style="display:flex;gap:8px;align-items:flex-start">${stIcon('waiting')}<h3>${p.title}</h3></div>
<div class="tx2" style="font-size:12px">${p.repo} <span class="mono">#${p.n}</span> by ${AUTHORS.mira.name}, opened 2 hours ago</div>
<div class="kv"><span>Branch</span><span class="mono" style="font-size:11.5px">${p.branch} → main</span></div>
<div class="kv"><span>Review</span><span class="c-waiting">Waiting for Priya N., Devon T.</span></div>
<div class="kv"><span>Changes</span><span>${p.files} files <b style="color:#81b88b">+${p.add}</b> <b style="color:#e2736b">−${p.del}</b></span></div>
<div class="sec">Checks <span class="k-running" style="text-transform:none;letter-spacing:0;margin-left:6px">3 of 5 running</span></div>
<div>${CHECKS.map((c) => `<div class="rw" style="height:24px;padding:0"><svg class="ic k-${c.st}" style="width:14px;height:14px"><use href="#i-${c.st === 'run' ? 'spinner' : c.st === 'ok' ? 'ok' : 'queued'}"/></svg><span class="t">${c.name}</span><span class="tx3 mono" style="font-size:11px">${c.time || 'queued'}</span></div>`).join('')}</div>
<div style="display:flex;gap:8px;margin-top:auto"><button class="bt pri">${ic('ext')}Open on GitHub</button><button class="bt">${ic('branch')}Checkout</button><button class="bt" aria-label="Copy link">${ic('copy')}</button></div></div>`
}

export function windowPrsBoard() {
  const order = [...PRS.filter((p) => p.sec === 'review'), ...PRS.filter((p) => p.sec === 'mine').sort((a, b) => a.min - b.min), ...PRS.filter((p) => p.sec === 'drafts')]
  const rows = order.map((p, i) => (i === 3 ? grp('My pull requests', 3) : i === 0 ? grp('Waiting for my review', 3, 'w') : i === 6 ? grp('Drafts', 1) : '') + pr(p, p.n === 421)).join('')
  const main = `<div class="tb2"><b>7 open</b><i></i><b>3 need you</b><i></i><span class="k-failing">1 of yours is failing</span><i></i><span class="c-changes">1 has changes requested</span><i></i>refreshed 2 min ago<i></i>github.com</div>
<div style="display:flex;gap:8px;padding:8px 12px;border-bottom:1px solid #2b2b2b;align-items:center">${chip('Repository', 'All')}${chip('Author', 'Anyone')}${chip('State', 'Open')}${chip('Checks', 'Any')}<span class="sp"></span>${search('Filter by title or number')}</div>
<div style="display:flex;flex:1;min-height:0"><div style="flex:1;min-width:0;display:flex;flex-direction:column">${th(cols)}${rows}</div>${inspector()}</div>`
  const caps = callout(1, '<b>Status line first</b>, same as Git Atlas: counts and what is wrong, then the table.', 300, 580, 380) + callout(2, '<b>CI and review state are columns</b>, not words in a tooltip. Sort and filter by either.', 300, 650, 380) + callout(3, '<b>The inspector replaces the hover card</b> and stays while you read the checks.', 300, 720, 380)
  return board(scene(900, `${menuBar({ app: 'Git Atlas' })}${win({ title: 'Pull requests', side: side('need'), main, tools: `<span class="tx3" style="font-size:12px">Sorted by updated</span>${ic('sort')}` })}${caps}`))
}

const kind = { pr: 'pr', issue: 'warn', ci: 'run', release: 'tag' }
const inbox = (n, sel) => `<div class="rw${sel ? ' sel' : ''}"><i style="width:7px;height:7px;border-radius:50%;background:${n.unread ? '#0a84ff' : 'transparent'};flex:none"></i><span class="tx2" style="display:flex">${ic(kind[n.kind])}</span><span class="tx2" style="width:84px">${n.repo}</span><span class="t" style="${n.unread ? 'color:#fff;font-weight:600' : ''}">${n.title}</span><span class="bgx2" style="color:#9d9d9d;border-color:#3c3c3c">${n.reason}</span><span class="tx3" style="width:56px;text-align:right">${age(n.min)}</span></div>`

function inboxInspector() {
  const p = PRS.find((x) => x.n === 231)
  return `<div class="ins"><div style="display:flex;gap:8px;align-items:flex-start">${stIcon('waiting')}<h3>${p.title}</h3></div>
<div class="tx2" style="font-size:12px">${p.repo} <span class="mono">#${p.n}</span> by ${AUTHORS.devon.name}, opened 21 minutes ago</div>
<div class="kv"><span>Reason</span><span>Review requested from you</span></div>
<div class="kv"><span>Branch</span><span class="mono" style="font-size:11.5px">${p.branch} → main</span></div>
<div class="kv"><span>Checks</span><span class="k-passing" style="display:flex;gap:5px;align-items:center">${ciIcon('passing')}4 of 4 passed</span></div>
<div class="kv"><span>Changes</span><span>${p.files} files <b style="color:#81b88b">+${p.add}</b> <b style="color:#e2736b">−${p.del}</b></span></div>
<div style="display:flex;gap:8px;margin-top:auto;flex-wrap:wrap"><button class="bt pri">${ic('pr')}Open</button><button class="bt">${ic('check')}Done</button><button class="bt">${ic('mute')}Mute</button></div></div>`
}

export function windowInboxBoard() {
  const main = `<div class="tb2"><b>4 unread</b><i></i>7 notifications<i></i>1 review requested<i></i>1 CI failure<i></i>refreshed 2 min ago</div>
<div style="display:flex;gap:8px;padding:8px 12px;border-bottom:1px solid #2b2b2b;align-items:center"><div class="sg"><button class="on">Unread<i>4</i></button><button>All</button><button>Participating</button></div>${chip('Reason', 'Any')}${chip('Repository', 'All')}<span class="sp"></span><button class="bt">${ic('check')}Mark all done</button>${search('Filter')}</div>
<div style="display:flex;flex:1;min-height:0"><div style="flex:1;min-width:0;display:flex;flex-direction:column">${th([['', 7], ['', 16], ['Repository', 84], ['Subject', 0], ['Reason', 110], ['Updated', 56]])}
${INBOX.map((n, i) => inbox(n, i === 0)).join('')}
<div style="padding:16px 12px;color:#6e7681;font-size:12px;line-height:1.45">Done items leave the list and come back only when something new happens. Muted threads stay out of the notch and out of notifications.</div></div>${inboxInspector()}</div>`
  const caps = callout(1, '<b>Same row, same columns</b> as the pull request table. Unread is the only emphasis.', 300, 640, 380) + callout(2, '<b>The inspector shows the thread</b> without opening GitHub: state, checks, files.', 300, 710, 380)
  return board(scene(900, `${menuBar({ app: 'Git Atlas' })}${win({ title: 'Inbox', side: side('inbox'), main, tools: `${ic('bell')}` })}${caps}`))
}

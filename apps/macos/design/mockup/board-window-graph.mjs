import { menuBar, scene, board, callout, stIcon, ciIcon, avatar, ic } from './desktop.mjs'
import { win, sbHead, sbItem, sbRepos, chip, search } from './window.mjs'
import { graphRows } from './graph-rows.mjs'
import { COMMITS, PEOPLE, fileObj, absolute } from './data.mjs'

const side = `${sbHead('Pull requests')}${sbItem('pr', 'Needs you', 4, false, 'w')}${sbItem('user', 'Mine', 3)}${sbItem('list', 'All open', 7)}
${sbHead('Inbox')}${sbItem('inbox', 'Unread', 4, false, 'b')}
${sbHead('Repositories')}${sbRepos('harbor-api')}${sbHead('Git')}${sbItem('graph', 'Graph', '', true)}${sbItem('changes', 'Changes', 6)}${sbItem('branch', 'Branches', 5)}${sbItem('tag', 'Tags', 4)}${sbItem('stash', 'Stashes', 1)}`

const colHead = `<div class="th" style="padding-left:12px"><span style="flex:1">Graph and subject</span><span style="width:26px"></span><span style="width:74px">Author</span><span style="width:56px">Commit</span><span style="width:58px;text-align:right">Date</span></div>`

function details() {
  const c = COMMITS.find((x) => x.id === 'r5')
  const who = PEOPLE[c.who]
  const files = c.files.map(fileObj).map((f) => `<div class="rw" style="height:24px;padding:0"><span class="cf-s s-${f.st}">${f.st}</span><span class="t">${f.name} <span class="tx3">${f.dir}</span></span><span class="mono" style="font-size:11px"><b style="color:#81b88b;font-weight:400">+${f.add}</b> <b style="color:#e2736b;font-weight:400">−${f.del}</b></span></div>`).join('')
  return `<div class="ins"><h3>${c.s}</h3>
<div style="display:flex;align-items:center;gap:8px">${avatar(c.who)}<span>${who.name}</span><span class="tx3">${absolute(c.min)}</span></div>
<div class="tx2" style="font-size:12px;line-height:1.45;white-space:pre-line">${c.body}</div>
<div class="kv"><span>Commit</span><span class="mono">${c.sha}</span></div>
<div class="kv"><span>Parent</span><span class="mono">9be7d04</span></div>
<div class="kv"><span>Pull request</span><span style="display:flex;gap:6px;align-items:center;color:#7cb4ff">${stIcon('waiting')}#421 <span class="c-waiting">waiting for review</span><span class="k-running" style="display:flex;gap:4px;align-items:center">${ciIcon('running')}3/5</span></span></div>
<div class="sec">5 files changed</div><div>${files}</div></div>`
}

export function windowGraphBoard() {
  const main = `<div class="tb2"><b>harbor-api</b><i></i><b>feature/rate-limiter</b> <span class="k-passing">↑2</span><i></i>6 changes<i></i>PR <b>#421</b> <span class="c-waiting">waiting for review</span><i></i><span class="k-running">checks running 3 of 5</span><i></i>fetched 2 min ago</div>
<div style="display:flex;gap:8px;padding:8px 12px;border-bottom:1px solid #2b2b2b;align-items:center">${chip('Branches', 'All')}${chip('Authors', 'Anyone')}${chip('Dates', 'Any')}<span class="sp"></span><button class="bt">${ic('sync')}Fetch</button><button class="bt">${ic('down')}Pull</button><button class="bt pri">${ic('up')}Push 2</button>${search('Find a commit')}</div>
<div style="display:flex;flex:1;min-height:0"><div style="flex:1;min-width:0">${colHead}${graphRows({ count: 20, H: 28, sel: 'r5', cols: 'wide' })}</div>${details()}</div>`
  const caps = callout(1, '<b>The graph is the same table</b> as in VS Code and in the notch, only wider. One implementation in Swift, three places.', 290, 790, 380, 380)
    + callout(2, '<b>Pull request and checks of the selected commit</b> sit in the details, so the two apps are one view.', 690, 790, 370, 370)
  return board(scene(900, `${menuBar({ app: 'Git Atlas' })}${win({ title: 'harbor-api', side, main, tools: `<span class="tx3" style="font-size:12px">Graph</span>` })}${caps}`))
}

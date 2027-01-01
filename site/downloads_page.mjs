// The Downloads page: what the releases of the repository hold, as plain HTML with no script and nothing loaded from other sites.
// Everything that comes from the releases (tags, file names, sizes, sums, dates) is checked against a strict pattern before it is
// written, and escaped when it is; a file that does not fit stops the build instead of reaching the page.

export const REPO = "Anoerak/git-atlas"
const EXTENSION_ID = "anoerak.git-atlas-vscode"
const PLUGIN_URL = "https://github.com/Anoerak/git-atlas-omarchy.git"

const TAG = /^(linux|vscode|macos)-v(\d+)\.(\d+)\.(\d+)$/
const EDGE = /^(linux|vscode)-edge$/
const FILE = /^[A-Za-z0-9._-]+$/
const SUM = /^sha256:([0-9a-f]{64})$/
const DAY = /^(\d{4}-\d{2}-\d{2})T/

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c])
const compare = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]
const megabytes = (n) => `${(n / 1e6).toFixed(1)} MB`

// The newest stable release of each app, and the edge pre-release of the apps that have one. Drafts, pre-releases and the beta tags
// of the macOS app are left out.
export function pick(releases) {
  const found = { linux: {}, vscode: {}, macos: {} }
  for (const release of releases) {
    if (release.draft) continue
    const tag = TAG.exec(release.tag_name)
    if (tag && !release.prerelease) {
      const version = [Number(tag[2]), Number(tag[3]), Number(tag[4])]
      const best = found[tag[1]].stable
      if (!best || compare(version, best.version) > 0) found[tag[1]].stable = { version, release }
    } else if (EDGE.test(release.tag_name) && release.prerelease) {
      found[release.tag_name.split("-")[0]].edge = release
    }
  }
  return found
}

function files(release) {
  return (release.assets || []).map((asset) => {
    const ok = typeof asset.name === "string" && FILE.test(asset.name) && Number.isSafeInteger(asset.size) && asset.size >= 0
    if (!ok) throw new Error(`unexpected file in ${release.tag_name}: ${JSON.stringify(asset.name)}`)
    const sum = SUM.exec(asset.digest || "")
    return { name: asset.name, size: asset.size, sum: sum ? sum[1] : null, url: `https://github.com/${REPO}/releases/download/${release.tag_name}/${asset.name}` }
  })
}

function day(release) {
  const match = DAY.exec(release.published_at || "")
  if (!match) throw new Error(`no date on ${release.tag_name}`)
  return match[1]
}

const releaseUrl = (release) => `https://github.com/${REPO}/releases/tag/${release.tag_name}`

const LINUX_KINDS = [
  { id: "arch", test: /-x86_64\.pkg\.tar\.zst$/, label: "Arch Linux and Omarchy, x86_64", command: (f) => `sudo pacman -U ${f}` },
  { id: "arch-arm", test: /-aarch64\.pkg\.tar\.zst$/, label: "Arch Linux ARM and Omarchy, aarch64", command: (f) => `sudo pacman -U ${f}` },
  { id: "fedora", test: /\.fc45\.x86_64\.rpm$/, label: "Fedora 45 and Bazzite, x86_64", command: (f) => `sudo dnf install ./${f}      # Fedora 45\nrpm-ostree install ./${f}    # Bazzite, then reboot` },
  { id: "fedora-arm", test: /\.fc45\.aarch64\.rpm$/, label: "Fedora 45, aarch64", command: (f) => `sudo dnf install ./${f}` },
]

function table(caption, rows) {
  const body = rows.map((f) => `<tr>
  <th scope="row">${esc(f.label)}</th>
  <td><a href="${esc(f.url)}">${esc(f.name)}</a><span class="sum">SHA-256 <code>${f.sum ? esc(f.sum) : "not listed"}</code></span></td>
  <td class="num">${megabytes(f.size)}</td>
</tr>`).join("\n")
  return `<div class="scroll"><table class="files">
<caption>${esc(caption)}</caption>
<thead><tr><th scope="col">For</th><th scope="col">File and checksum</th><th scope="col">Size</th></tr></thead>
<tbody>
${body}
</tbody>
</table></div>`
}

const pre = (text) => `<pre><code>${esc(text)}</code></pre>`

function edge(release, title, label) {
  if (!release) return ""
  const built = /Built from ([0-9a-f]{7,40})\b/.exec(release.body || "")
  const rows = files(release).map((f) => ({ ...f, label }))
  return `<details>
<summary>${esc(title)}</summary>
<p class="note">Built from the latest change to <code>main</code>${built ? ` (<code>${esc(built[1])}</code>)` : ""} and replaced on every change. It is not tested the way a release is. Published ${day(release)}.</p>
${rows.length ? table(title, rows) : ""}
</details>`
}

function linuxSection(found) {
  const stable = found.linux.stable
  if (!stable) return `<p>There is no stable release of the Linux app yet. <a href="https://github.com/${REPO}/releases">Releases</a> has what exists.</p>`
  const release = stable.release
  const all = files(release)
  const rows = []
  const commands = []
  for (const kind of LINUX_KINDS) {
    const file = all.find((f) => kind.test.test(f.name))
    if (!file) continue
    rows.push({ ...file, label: kind.label })
    commands.push(kind.command(file.name))
  }
  for (const file of all) if (!rows.some((r) => r.name === file.name)) rows.push({ ...file, label: "Other file" })
  const needsArm = !all.some((f) => /-aarch64\.pkg\.tar\./.test(f.name))
  const arm = needsArm ? `<h3>Arch Linux ARM and Omarchy on aarch64</h3>
<p>This release holds no Arch package for aarch64. Build one from the recipe of the release tag instead; it needs the base development tools and asks for sudo to install the build dependencies and the package.</p>
${pre(`mkdir git-atlas-build && cd git-atlas-build\ncurl -LO https://raw.githubusercontent.com/${REPO}/${release.tag_name}/apps/linux/packaging/aur/PKGBUILD\nmakepkg -si`)}` : ""
  return `<p class="meta">Version ${stable.version.join(".")}, released ${day(release)}. <a href="${esc(releaseUrl(release))}">Release notes</a></p>
<p>The packages need git, GTK 4.14 or newer, libadwaita 1.8 or newer, libsoup 3 and libsecret. A keyring such as GNOME Keyring or KWallet keeps the GitHub token.</p>
${rows.length ? table(`Git Atlas for Linux ${stable.version.join(".")}`, rows) : "<p>This release holds no files.</p>"}
${commands.length ? `<h3>Install</h3>\n${pre(commands.join("\n"))}` : ""}
<p class="note">The packages are not signed yet, and <a href="https://github.com/${REPO}/blob/main/SECURITY.md">SECURITY.md</a> says what that means. Compare a download with the checksum above: <code>sha256sum &lt;file&gt;</code>.</p>
${arm}
<h3>The bar widget on Omarchy</h3>
<p>After the app is installed, add the widget as a plugin of the Omarchy shell:</p>
${pre(`omarchy plugin add ${PLUGIN_URL} --enable`)}
${edge(found.linux.edge, "Newest build from main", "Edge build")}`
}

function vscodeSection(found) {
  const stable = found.vscode.stable
  const store = `https://marketplace.visualstudio.com/items?itemName=${EXTENSION_ID}`
  const head = `<p>From the <a href="${store}">Visual Studio Marketplace</a>, or in a terminal:</p>\n${pre(`code --install-extension ${EXTENSION_ID}`)}`
  if (!stable) return head
  const release = stable.release
  const rows = files(release).map((f) => ({ ...f, label: "VS Code and compatible editors" }))
  const vsix = rows.find((f) => f.name.endsWith(".vsix"))
  return `<p class="meta">Version ${stable.version.join(".")}, released ${day(release)}. <a href="${esc(releaseUrl(release))}">Release notes</a></p>
${head}
${rows.length ? `<p>The same extension as a file, for an editor without the Marketplace or for a machine with no network:</p>\n${table(`Git Atlas for VS Code ${stable.version.join(".")}`, rows)}` : ""}
${vsix ? pre(`code --install-extension ${vsix.name}`) : ""}
${edge(found.vscode.edge, "Newest build from main", "Edge build")}`
}

// A file of this name is attached to a release by hand, and apps/macos/tools/build-release.sh gives it only to a build Apple has notarized.
function macosSection(found) {
  const source = `${pre("make macos-install TEAM=<team id>")}
<p><a href="https://github.com/${REPO}/blob/main/apps/macos/README.md">The macOS README</a> has the details.</p>`
  const stable = found.macos.stable
  if (!stable) return `<p>The macOS app is a beta and has no download. You build it from source with your own Apple developer team, and the project never stores a team id. It needs macOS 27.3 and Xcode.</p>
${source}`
  const release = stable.release
  const version = stable.version.join(".")
  const head = `<p class="meta">Version ${version}, released ${day(release)}. <a href="${esc(releaseUrl(release))}">Release notes</a></p>`
  const download = files(release).find((f) => f.name === `GitAtlas-${version}.zip`)
  if (!download) return `${head}
<p>This release holds no download. Build it from source with your own Apple developer team; the project never stores a team id. It needs macOS 27.3 and Xcode.</p>
${source}`
  return `${head}
<p>For a Mac with Apple silicon and macOS 27 or later; the system Live Activity needs 27.3. The app is signed with a Developer ID and notarized by Apple. Unzip it and move Git Atlas to Applications.</p>
${table(`Git Atlas for macOS ${version}`, [{ ...download, label: "macOS 27 or later, Apple silicon" }])}
<p class="note">Compare the download with the checksum above: <code>shasum -a 256 &lt;file&gt;</code>.</p>
<h3>Build it from source</h3>
<p>With Xcode and your own Apple developer team; the project never stores a team id.</p>
${source}`
}

const NAV = (current) => `<nav aria-label="Pages">
      <a href="./"${current === "demo" ? ' aria-current="page"' : ""}>Demo</a>
      <a href="downloads.html"${current === "downloads" ? ' aria-current="page"' : ""}>Downloads</a>
    </nav>`

export function render(releases, { now }) {
  const found = pick(releases)
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Git Atlas: downloads</title>
<meta name="description" content="Packages of Git Atlas for Arch, Omarchy, Fedora and Bazzite, and the VS Code extension, with their sizes and checksums.">
<meta name="color-scheme" content="dark">
<link rel="icon" href="icon.png">
<link rel="stylesheet" href="style.css">
</head>
<body>
<a class="skip" href="#main">Skip to the downloads</a>

<header class="top">
  <img src="icon.png" alt="" width="64" height="64">
  <div>
    <h1>Git Atlas</h1>
    <p class="lead">Downloads</p>
  </div>
  ${NAV("downloads")}
</header>

<main id="main">
  <p>Each app is released on its own, so each has its own newest version below. The files are the ones attached to the <a href="https://github.com/${REPO}/releases">releases</a> of the repository.</p>

  <section aria-labelledby="linux-title">
    <h2 id="linux-title">Linux</h2>
${linuxSection(found)}
  </section>

  <section aria-labelledby="vscode-title">
    <h2 id="vscode-title">VS Code</h2>
${vscodeSection(found)}
  </section>

  <section aria-labelledby="macos-title">
    <h2 id="macos-title">macOS</h2>
${macosSection(found)}
  </section>
</main>

<footer>
  <p>This list was built on ${esc(now.toISOString().slice(0, 10))} from the releases of the repository. Git Atlas is free software under the <a href="https://github.com/${REPO}/blob/main/LICENSE">MIT license</a>. This page sets no cookies and loads nothing from other sites.</p>
</footer>
</body>
</html>
`
}

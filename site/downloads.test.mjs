// The Downloads page is built from the releases list of GitHub. These tests feed it releases shaped like the real ones and check what
// it picks, what it writes and what it refuses. Run them with: node --test site/downloads.test.mjs
import { test } from "node:test"
import assert from "node:assert/strict"
import { pick, render, REPO } from "./downloads_page.mjs"

const sum = (c) => `sha256:${c.repeat(64)}`
const asset = (name, size = 2_000_000, c = "a") => ({ name, size, digest: sum(c) })
const release = (tag, assets = [], more = {}) => ({ tag_name: tag, draft: false, prerelease: false, published_at: "2026-12-30T16:18:15Z", body: "", assets, ...more })

const LINUX = [
  asset("git-atlas-1.0.0-1.56-x86_64.pkg.tar.zst", 3_723_827, "a"),
  asset("git-atlas-1.0.0-1.56.fc45.aarch64.rpm", 2_743_505, "b"),
  asset("git-atlas-1.0.0-1.56.fc45.x86_64.rpm", 2_918_079, "c"),
]

const releases = () => [
  release("vscode-v1.0.3", [], { draft: true }),
  release("macos-v0.1.0-beta.11", [], { draft: true }),
  release("vscode-v1.0.2", [asset("git-atlas-vscode-1.0.2.vsix", 900_000, "d")], { published_at: "2026-12-29T10:00:00Z" }),
  release("linux-v1.0.1", [], { draft: true }),
  release("linux-v1.0.0", LINUX),
  release("linux-v0.1.0"),
  release("linux-edge", [asset("git-atlas-1.0.0-1.57-x86_64.pkg.tar.zst", 3_700_000, "e")], { prerelease: true, body: "Latest main. Built from 4d491ee." }),
  release("vscode-edge", [asset("git-atlas-vscode-1.0.2-edge.vsix", 900_000, "f")], { prerelease: true }),
  release("macos-v0.1.0-beta.10", [], { prerelease: true }),
]

const page = (list = releases()) => render(list, { now: new Date("2026-12-31T08:00:00Z") })

test("pick takes the highest stable version, never a draft, a pre-release or a beta tag", () => {
  const found = pick(releases())
  assert.equal(found.linux.stable.version.join("."), "1.0.0")
  assert.equal(found.vscode.stable.version.join("."), "1.0.2")
  assert.equal(found.macos.stable, undefined)
  assert.equal(found.linux.edge.tag_name, "linux-edge")
  assert.equal(found.vscode.edge.tag_name, "vscode-edge")
})

test("pick compares versions as numbers, not as text", () => {
  const found = pick([release("linux-v1.9.0"), release("linux-v1.10.0"), release("linux-v1.2.0")])
  assert.equal(found.linux.stable.version.join("."), "1.10.0")
})

test("the Linux table lists every file with its link, size and checksum", () => {
  const html = page()
  for (const f of LINUX) {
    assert.ok(html.includes(`href="https://github.com/${REPO}/releases/download/linux-v1.0.0/${f.name}"`), f.name)
    assert.ok(html.includes(f.digest.slice("sha256:".length)), `${f.name} sum`)
  }
  assert.ok(html.includes("3.7 MB") && html.includes("2.7 MB") && html.includes("2.9 MB"))
  assert.ok(html.includes("Version 1.0.0, released 2026-12-30."))
})

test("the install commands name the files of the release", () => {
  const html = page()
  assert.ok(html.includes("sudo pacman -U git-atlas-1.0.0-1.56-x86_64.pkg.tar.zst"))
  assert.ok(html.includes("sudo dnf install ./git-atlas-1.0.0-1.56.fc45.x86_64.rpm"))
  assert.ok(html.includes("rpm-ostree install ./git-atlas-1.0.0-1.56.fc45.x86_64.rpm"))
  assert.ok(html.includes("sudo dnf install ./git-atlas-1.0.0-1.56.fc45.aarch64.rpm"))
})

test("without an Arch package for aarch64 the page gives the recipe of the tag", () => {
  const html = page()
  assert.ok(html.includes(`curl -LO https://raw.githubusercontent.com/${REPO}/linux-v1.0.0/apps/linux/packaging/aur/PKGBUILD`))
  assert.ok(html.includes("makepkg -si"))
  assert.ok(html.includes("This release holds no Arch package for aarch64."))
  assert.ok(!html.includes("Arch Linux ARM and Omarchy, aarch64"))
})

test("with an Arch package for aarch64 the page lists it, gives its install command and no recipe", () => {
  const list = releases()
  list.find((r) => r.tag_name === "linux-v1.0.0").assets.push(asset("git-atlas-1.0.0-1.56-aarch64.pkg.tar.zst", 3_600_000, "7"))
  const html = page(list)
  assert.ok(html.includes(`href="https://github.com/${REPO}/releases/download/linux-v1.0.0/git-atlas-1.0.0-1.56-aarch64.pkg.tar.zst"`))
  assert.ok(html.includes("Arch Linux ARM and Omarchy, aarch64"))
  assert.ok(html.includes("7".repeat(64)) && html.includes("3.6 MB"))
  assert.ok(html.includes("sudo pacman -U git-atlas-1.0.0-1.56-aarch64.pkg.tar.zst"))
  assert.ok(!html.includes("makepkg -si") && !html.includes("holds no Arch package for aarch64"))
  assert.ok(!html.includes("Other file"))
})

test("the extension is offered from the store and as a file", () => {
  const html = page()
  assert.ok(html.includes("code --install-extension anoerak.git-atlas-vscode"))
  assert.ok(html.includes("code --install-extension git-atlas-vscode-1.0.2.vsix"))
  assert.ok(html.includes("Version 1.0.2, released 2026-12-29."))
})

test("the edge builds sit in a closed section and say they are not tested like a release", () => {
  const html = page()
  assert.equal(html.match(/<details>/g).length, 2)
  assert.ok(html.includes("<code>4d491ee</code>"))
  assert.ok(html.includes("It is not tested the way a release is."))
})

test("macOS has no download and the page says how to build it", () => {
  const html = page()
  assert.ok(html.includes("make macos-install TEAM=&lt;team id&gt;"))
  assert.ok(!html.includes("macos-v0.1.0-beta"))
})

test("a stable macOS release lists its notarized file, with the checksum and no other file", () => {
  const assets = [asset("GitAtlas-1.0.0.zip", 6_400_000, "9"), asset("GitAtlas-1.0.0-unnotarized.zip", 6_400_000, "8")]
  const html = page([...releases(), release("macos-v1.0.0", assets)])
  assert.ok(html.includes(`https://github.com/${REPO}/releases/download/macos-v1.0.0/GitAtlas-1.0.0.zip`))
  assert.ok(html.includes("9".repeat(64)))
  assert.ok(html.includes("notarized by Apple"))
  assert.ok(html.includes("make macos-install TEAM=&lt;team id&gt;"))
  assert.ok(!html.includes("unnotarized"))
  assert.ok(!html.includes("has no download"))
})

test("a stable macOS release without the file says so and does not call the app a beta", () => {
  const html = page([release("macos-v1.0.0")])
  assert.ok(html.includes("This release holds no download."))
  assert.ok(!html.includes("notarized"))
  assert.ok(!html.includes("is a beta"))
})

test("the page loads no script and nothing from another site, and links only to places we name", () => {
  const html = page()
  assert.ok(!/<script/i.test(html))
  assert.ok(!/(src|href)="\/\//.test(html))
  assert.deepEqual([...html.matchAll(/\bsrc="([^"]+)"/g)].map((m) => m[1]), ["icon.png"])
  assert.deepEqual([...html.matchAll(/<link [^>]*href="([^"]+)"/g)].map((m) => m[1]), ["icon.png", "style.css"])
  const hosts = new Set([...html.matchAll(/href="https?:\/\/([^/"]+)/g)].map((m) => m[1]))
  assert.deepEqual([...hosts].sort(), ["github.com", "marketplace.visualstudio.com"])
})

test("a file name that is not a plain file name stops the build", () => {
  for (const name of ["a/b.rpm", 'x"y.rpm', "x y.rpm", "<b>.rpm", "", undefined, "..%2f.rpm"]) {
    const list = [release("linux-v1.0.0", [{ name, size: 1, digest: sum("a") }])]
    assert.throws(() => page(list), /unexpected file/, String(name))
  }
  assert.throws(() => page([release("linux-v1.0.0", [{ name: "a.rpm", size: -1 }])]), /unexpected file/)
  assert.throws(() => page([release("linux-v1.0.0", [{ name: "a.rpm", size: "9" }])]), /unexpected file/)
})

test("a digest that is not a sha256 is shown as not listed, never written", () => {
  const list = [release("linux-v1.0.0", [{ name: "git-atlas-1.0.0-1.1-x86_64.pkg.tar.zst", size: 5, digest: '"><script>alert(1)</script>' }])]
  const html = page(list)
  assert.ok(html.includes("not listed"))
  assert.ok(!html.includes("alert(1)"))
})

test("text from a release body is escaped and only a short hash is taken from it", () => {
  const list = [release("linux-v1.0.0", LINUX), release("linux-edge", [], { prerelease: true, body: "Built from <img src=x onerror=1>" })]
  const html = page(list)
  assert.ok(!html.includes("onerror"))
})

test("an app without a stable release gets a plain sentence, not an error", () => {
  const html = page([release("linux-edge", [], { prerelease: true })])
  assert.ok(html.includes("There is no stable release of the Linux app yet."))
  assert.ok(html.includes("code --install-extension anoerak.git-atlas-vscode"))
})

test("a release without a date stops the build", () => {
  assert.throws(() => page([release("linux-v1.0.0", LINUX, { published_at: null })]), /no date/)
})

test("the footer says when the list was built", () => {
  assert.ok(page().includes("This list was built on 2026-12-31 from the releases of the repository."))
})

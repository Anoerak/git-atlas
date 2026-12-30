// Writes downloads.html from the releases of the repository: node site/downloads_build.mjs <out file>
// RELEASES_JSON names a file holding the releases list, used instead of asking GitHub (for the tests and for working offline).
// GITHUB_TOKEN, when set, is sent to api.github.com only, to lift the rate limit of an anonymous read; the build never needs it.
import fs from "node:fs"
import { REPO, render } from "./downloads_page.mjs"

const API = "https://api.github.com/"

async function fetchAll() {
  const headers = { Accept: "application/vnd.github+json", "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "git-atlas-site-build" }
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`
  const all = []
  let url = `${API}repos/${REPO}/releases?per_page=100`
  for (let page = 0; url && page < 10; page++) {
    const res = await fetch(url, { headers, signal: AbortSignal.timeout(30000) })
    if (!res.ok) throw new Error(`GitHub answered ${res.status} for ${url}`)
    all.push(...(await res.json()))
    url = /<([^>]+)>;\s*rel="next"/.exec(res.headers.get("link") || "")?.[1]
    if (url && !url.startsWith(API)) throw new Error(`the next page is not on ${API}: ${url}`)
  }
  return all
}

const out = process.argv[2]
if (!out) {
  console.error("usage: node site/downloads_build.mjs <out file>")
  process.exit(2)
}
const releases = process.env.RELEASES_JSON ? JSON.parse(fs.readFileSync(process.env.RELEASES_JSON, "utf8")) : await fetchAll()
fs.writeFileSync(out, render(releases, { now: new Date() }))
console.log(`Wrote ${out}`)

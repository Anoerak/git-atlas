import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parseRemoteUrl } from '../../src/core/pr/repos/remote-parser.ts'

const ACME_APP = { host: 'github.com', owner: 'acme', name: 'app' }

const parsed: [string, { host: string; owner: string; name: string }][] = [
  ['git@github.com:acme/app.git', ACME_APP],
  ['git@github.com:acme/app', ACME_APP],
  ['https://github.com/acme/app', ACME_APP],
  ['https://github.com/acme/app.git', ACME_APP],
  ['https://github.com/acme/app/', ACME_APP],
  ['ssh://git@github.com/acme/app', ACME_APP],
  ['ssh://git@github.com/acme/app.git', ACME_APP],
  ['ssh://git@github.com:22/acme/app.git', ACME_APP],
  ['ssh://git@ssh.github.com:443/acme/app.git', ACME_APP],
  ['git://github.com/acme/app.git', ACME_APP],
  ['  https://github.com/acme/app.git\n', ACME_APP],
  ['https://user:token@github.com/acme/app.git', ACME_APP],
  ['https://GitHub.com/acme/app', ACME_APP],
  ['https://github.com/Acme/App', { host: 'github.com', owner: 'Acme', name: 'App' }],
  ['https://github.com/acme/my.repo.git', { host: 'github.com', owner: 'acme', name: 'my.repo' }],
  ['https://tenant.ghe.com/acme/harbor-api', { host: 'tenant.ghe.com', owner: 'acme', name: 'harbor-api' }],
  ['https://tenant.ghe.com/acme/smoke-tests---browser.git', { host: 'tenant.ghe.com', owner: 'acme', name: 'smoke-tests---browser' }],
  ['git@tenant.ghe.com:acme/quill-docs.git', { host: 'tenant.ghe.com', owner: 'acme', name: 'quill-docs' }],
  ['https://ghe.example.com/acme/app.git', { host: 'ghe.example.com', owner: 'acme', name: 'app' }],
]

for (const [url, expected] of parsed) {
  test(`parses ${url.trim()}`, () => {
    assert.deepEqual(parseRemoteUrl(url), expected)
  })
}

const rejected = ['', '/Users/me/repo', 'C:/work/repo', 'file:///tmp/repo.git', 'https://github.com/acme', 'not a url']

for (const url of rejected) {
  test(`rejects "${url}"`, () => {
    assert.equal(parseRemoteUrl(url), undefined)
  })
}

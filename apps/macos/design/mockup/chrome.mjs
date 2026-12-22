import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { setTimeout as sleep } from 'node:timers/promises'

const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
// A random port: another session may be driving its own headless Chrome on a fixed one.
const PORT = Number(process.env.CDP_PORT ?? 9400 + Math.floor(Math.random() * 500))
const START_TRIES = 60

async function findPage() {
  for (let i = 0; i < START_TRIES; i++) {
    try {
      const targets = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()
      const page = targets.find((target) => target.type === 'page')
      if (page) return page
    } catch {
      // Chrome is still starting.
    }
    await sleep(250)
  }
  throw new Error('Chrome did not open its debugging port')
}

// A separate headless Chrome with a throwaway profile: nothing of the user's own browser is touched.
export async function launchChrome() {
  const profile = mkdtempSync(join(tmpdir(), 'git-atlas-chrome-'))
  const args = ['--headless=new', `--remote-debugging-port=${PORT}`, '--remote-allow-origins=*', `--user-data-dir=${profile}`, '--no-first-run', '--hide-scrollbars', 'about:blank']
  const process = spawn(CHROME, args, { stdio: 'ignore' })
  const socket = new WebSocket((await findPage()).webSocketDebuggerUrl)
  await new Promise((resolve) => socket.addEventListener('open', resolve, { once: true }))
  const pending = new Map()
  let counter = 0
  socket.addEventListener('message', (event) => {
    const message = JSON.parse(event.data)
    const waiter = pending.get(message.id)
    if (!waiter) return
    pending.delete(message.id)
    if (message.error) waiter.reject(new Error(message.error.message))
    else waiter.resolve(message.result)
  })
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++counter
    pending.set(id, { resolve, reject })
    socket.send(JSON.stringify({ id, method, params }))
  })
  const close = async () => {
    socket.close()
    process.kill()
    await once(process, 'exit')
    rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 })
  }
  return { send, close }
}

export async function evaluate(chrome, expression) {
  const result = await chrome.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
  if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? 'evaluate failed')
  return result.result.value
}

export async function setViewport(chrome, width, height, scale) {
  // A headless page is never focused, so focus events would not fire.
  await chrome.send('Emulation.setFocusEmulationEnabled', { enabled: true })
  await chrome.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: false })
}

export async function loadPage(chrome, url, ready) {
  await chrome.send('Page.navigate', { url })
  for (let i = 0; i < START_TRIES; i++) {
    if (await evaluate(chrome, ready).catch(() => false)) return
    await sleep(250)
  }
  throw new Error(`The page did not become ready: ${url}`)
}

export async function screenshot(chrome, file) {
  const { data } = await chrome.send('Page.captureScreenshot', { format: 'png' })
  writeFileSync(file, Buffer.from(data, 'base64'))
}

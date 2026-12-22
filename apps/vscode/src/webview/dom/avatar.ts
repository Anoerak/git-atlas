import { avatarHue, initials } from '../../core/format/avatar.ts'
import { state } from '../state/store.ts'

const PICTURE_SIZE = 64

// One lookup per picture for the whole session: the browser caches hits, and a miss (Gravatar answers 404) is remembered here.
const lookups = new Map<string, Promise<boolean>>()

function probe(url: string): Promise<boolean> {
  return new Promise((resolve) => {
    const image = new Image()
    image.referrerPolicy = 'no-referrer'
    image.addEventListener('load', () => resolve(true))
    image.addEventListener('error', () => resolve(false))
    image.src = url
  })
}

function lookup(url: string): Promise<boolean> {
  let result = lookups.get(url)
  if (!result) {
    result = probe(url)
    lookups.set(url, result)
  }
  return result
}

// The picture sits on top of the initials, which stay when there is no picture. Rows are recycled, so the target is checked again.
function showPicture(element: HTMLElement, url: string): void {
  const image = document.createElement('img')
  image.alt = ''
  image.referrerPolicy = 'no-referrer'
  image.addEventListener('load', () => {
    if (element.dataset.avatar === url) element.classList.add('has-picture')
  })
  image.src = url
  element.append(image)
}

// A picture whose address is known (GitHub sends one for each person), over the initials.
export function fillAvatarUrl(element: HTMLElement, name: string, url: string): void {
  element.textContent = name ? initials(name) : ''
  element.classList.remove('has-picture')
  element.style.setProperty('--hue', String(avatarHue(name)))
  delete element.dataset.avatar
  if (!url.startsWith('https://')) return
  element.dataset.avatar = url
  showPicture(element, url)
}

export function fillAvatar(element: HTMLElement, name: string, key: string): void {
  element.textContent = name ? initials(name) : ''
  element.classList.remove('has-picture')
  element.style.setProperty('--hue', String(avatarHue(name)))
  delete element.dataset.avatar
  const base = state.avatarBase
  if (!base || !key || !name) return
  const url = `${base}${key}?s=${PICTURE_SIZE}&d=404`
  element.dataset.avatar = url
  void lookup(url).then((found) => {
    if (found && element.dataset.avatar === url) showPicture(element, url)
  })
}

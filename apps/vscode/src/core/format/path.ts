export function splitPath(path: string): { name: string; dir: string } {
  const cut = path.lastIndexOf('/')
  return { name: path.slice(cut + 1), dir: cut < 0 ? '' : path.slice(0, cut + 1) }
}

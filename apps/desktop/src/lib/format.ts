/** Formats numbers, durations and excerpts for the UI. Pure functions, unit-tested. */

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return unit === 0 ? `${bytes} B` : `${value.toFixed(1)} ${units[unit]}`
}

export function formatDuration(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) return '—'
  if (ms < 1000) return `${Math.round(ms)} ms`
  if (ms < 60_000) return `${(ms / 1000).toFixed(1)} s`
  return `${Math.floor(ms / 60_000)}m ${Math.round((ms % 60_000) / 1000)}s`
}

/** Relative time, with an absolute fallback for anything older than a week. */
export function relativeTime(timestamp: number, now: number = Date.now()): string {
  if (!Number.isFinite(timestamp) || timestamp <= 0) return 'never'
  const delta = now - timestamp
  if (delta < 0) return 'just now'
  const minute = 60_000
  if (delta < minute) return 'just now'
  if (delta < 60 * minute) return `${Math.floor(delta / minute)}m ago`
  if (delta < 24 * 60 * minute) return `${Math.floor(delta / (60 * minute))}h ago`
  if (delta < 7 * 24 * 60 * minute) return `${Math.floor(delta / (24 * 60 * minute))}d ago`
  return new Date(timestamp).toLocaleDateString()
}

export function truncate(text: string, max: number): string {
  if (text.length <= max) return text
  return `${text.slice(0, Math.max(0, max - 1))}…`
}

/**
 * Split a backend excerpt into plain and highlighted runs.
 * The backend marks matches with «guillemets»; they are converted to data,
 * never to raw HTML.
 */
export function excerptParts(excerpt: string): Array<{ text: string; hit: boolean }> {
  const parts: Array<{ text: string; hit: boolean }> = []
  let index = 0
  while (index < excerpt.length) {
    const start = excerpt.indexOf('«', index)
    if (start === -1) {
      parts.push({ text: excerpt.slice(index), hit: false })
      break
    }
    const end = excerpt.indexOf('»', start + 1)
    if (end === -1) {
      parts.push({ text: excerpt.slice(index), hit: false })
      break
    }
    if (start > index) parts.push({ text: excerpt.slice(index, start), hit: false })
    parts.push({ text: excerpt.slice(start + 1, end), hit: true })
    index = end + 1
  }
  return parts.filter((part) => part.text.length > 0)
}

export function basename(path: string): string {
  const parts = path.split('/')
  return parts[parts.length - 1] || path
}

export function dirname(path: string): string {
  const index = path.lastIndexOf('/')
  return index <= 0 ? path : path.slice(0, index)
}

/** One-line diff summary for a write proposal. */
export function diffSummary(before: string, after: string): { added: number; removed: number } {
  const beforeLines = before ? before.split('\n') : []
  const afterLines = after ? after.split('\n') : []
  const beforeSet = new Map<string, number>()
  for (const line of beforeLines) beforeSet.set(line, (beforeSet.get(line) ?? 0) + 1)
  let added = 0
  for (const line of afterLines) {
    const count = beforeSet.get(line) ?? 0
    if (count > 0) beforeSet.set(line, count - 1)
    else added += 1
  }
  let removed = 0
  for (const count of beforeSet.values()) removed += count
  return { added, removed }
}

export function percent(part: number, total: number): number {
  if (total <= 0) return 0
  return Math.max(0, Math.min(100, Math.round((part / total) * 100)))
}

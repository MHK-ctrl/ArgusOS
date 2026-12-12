import { describe, expect, it } from 'vitest'
import { basename, diffSummary, excerptParts, formatBytes, formatDuration, percent, relativeTime, truncate } from './format'

describe('formatBytes', () => {
  it('formats small and large values', () => {
    expect(formatBytes(0)).toBe('0 B')
    expect(formatBytes(512)).toBe('512 B')
    expect(formatBytes(2048)).toBe('2.0 KB')
    expect(formatBytes(5 * 1024 * 1024)).toBe('5.0 MB')
  })
})

describe('formatDuration', () => {
  it('switches units', () => {
    expect(formatDuration(42)).toBe('42 ms')
    expect(formatDuration(1500)).toBe('1.5 s')
    expect(formatDuration(65_000)).toBe('1m 5s')
    expect(formatDuration(-1)).toBe('—')
  })
})

describe('relativeTime', () => {
  const now = 10_000_000_000
  it('describes recent and old timestamps', () => {
    expect(relativeTime(now - 10_000, now)).toBe('just now')
    expect(relativeTime(now - 60_000 * 5, now)).toBe('5m ago')
    expect(relativeTime(now - 3_600_000 * 3, now)).toBe('3h ago')
    expect(relativeTime(0, now)).toBe('never')
  })
})

describe('excerptParts', () => {
  it('marks only the highlighted runs and never injects html', () => {
    const parts = excerptParts('a «launch» b <script>')
    expect(parts).toEqual([
      { text: 'a ', hit: false },
      { text: 'launch', hit: true },
      { text: ' b <script>', hit: false },
    ])
  })

  it('handles an unclosed marker without dropping text', () => {
    expect(excerptParts('before «unclosed')).toEqual([{ text: 'before «unclosed', hit: false }])
  })
})

describe('diffSummary', () => {
  it('counts added and removed lines', () => {
    expect(diffSummary('a\nb', 'a\nc')).toEqual({ added: 1, removed: 1 })
    expect(diffSummary('', 'new')).toEqual({ added: 1, removed: 0 })
  })
})

describe('helpers', () => {
  it('basename and truncate', () => {
    expect(basename('/a/b/c.md')).toBe('c.md')
    expect(truncate('abcdef', 4)).toBe('abc…')
    expect(percent(1, 4)).toBe(25)
    expect(percent(1, 0)).toBe(0)
  })
})

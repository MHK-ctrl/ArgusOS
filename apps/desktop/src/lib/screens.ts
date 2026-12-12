export const SCREENS = [
  { id: 'command', label: 'Command Center', hint: 'Ask, delegate, and keep the thread', keys: '1' },
  { id: 'search', label: 'Neural Search', hint: 'Find files by what they say', keys: '2' },
  { id: 'projects', label: 'Projects', hint: 'Folders, memory and decisions per project', keys: '3' },
  { id: 'agents', label: 'Agent Hub', hint: 'Scoped agents and their capabilities', keys: '4' },
  { id: 'memory', label: 'Memory', hint: 'Confirmed facts, with provenance', keys: '5' },
  { id: 'models', label: 'Models', hint: 'Local-first providers and routing', keys: '6' },
  { id: 'activity', label: 'Activity', hint: 'Every action, every denial', keys: '7' },
  { id: 'settings', label: 'Settings', hint: 'Indexing, retention, appearance', keys: '8' },
] as const

export type ScreenId = (typeof SCREENS)[number]['id']

export function isScreenId(value: string): value is ScreenId {
  return SCREENS.some((screen) => screen.id === value)
}

export function screenLabel(id: ScreenId): string {
  return SCREENS.find((screen) => screen.id === id)?.label ?? id
}

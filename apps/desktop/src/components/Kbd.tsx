import type { HTMLAttributes, ReactNode } from 'react'

export interface KbdProps extends HTMLAttributes<HTMLElement> {
  children: ReactNode
}

/** Keycap. Adapted from Freebuff Pro UI's Kbd. */
export function Kbd({ children, className, ...rest }: KbdProps) {
  return (
    <kbd className={['kbd', className].filter(Boolean).join(' ')} {...rest}>
      {children}
    </kbd>
  )
}

/** Renders “⌘K” on macOS and “Ctrl K” elsewhere. */
export function Shortcut({ keys }: { keys: string }) {
  const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent)
  const parts = isMac ? keys.replace('Mod', '⌘').split('+') : keys.replace('Mod', 'Ctrl').split('+')
  return (
    <span className="row-tight" aria-hidden>
      {parts.map((part) => (
        <Kbd key={part}>{part}</Kbd>
      ))}
    </span>
  )
}

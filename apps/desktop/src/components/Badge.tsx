import type { HTMLAttributes, ReactNode } from 'react'

export type BadgeTone = 'neutral' | 'brand' | 'success' | 'warning' | 'danger' | 'info'

export interface BadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone
  dot?: boolean
  children: ReactNode
}

/** Status pill. Adapted from Freebuff Pro UI's Badge. */
export function Badge({ tone = 'neutral', dot = false, className, children, ...rest }: BadgeProps) {
  return (
    <span className={['badge', className].filter(Boolean).join(' ')} data-tone={tone} {...rest}>
      {dot ? <span className="dot" data-tone={tone === 'success' ? 'ok' : tone === 'warning' ? 'warn' : 'off'} aria-hidden /> : null}
      {children}
    </span>
  )
}

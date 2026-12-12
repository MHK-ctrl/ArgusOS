import type { ReactNode } from 'react'

export type NoticeTone = 'neutral' | 'success' | 'warning' | 'danger'

/** Inline status message. Never a toast that disappears before it is read. */
export function Notice({
  tone = 'neutral',
  title,
  children,
  action,
}: {
  tone?: NoticeTone
  title?: ReactNode
  children: ReactNode
  action?: ReactNode
}) {
  return (
    <div className="notice" data-tone={tone} role={tone === 'danger' ? 'alert' : 'status'}>
      <div className="grow" style={{ flex: 1, minWidth: 0 }}>
        {title ? <div style={{ fontWeight: 600, marginBottom: 2 }}>{title}</div> : null}
        <div className="small" style={{ color: 'var(--fb-color-muted)' }}>
          {children}
        </div>
      </div>
      {action}
    </div>
  )
}

export function PageHeader({
  title,
  subtitle,
  actions,
}: {
  title: ReactNode
  subtitle?: ReactNode
  actions?: ReactNode
}) {
  return (
    <header className="page-header">
      <div style={{ minWidth: 0 }}>
        <h1>{title}</h1>
        {subtitle ? <p className="page-sub">{subtitle}</p> : null}
      </div>
      {actions ? <div className="page-actions">{actions}</div> : null}
    </header>
  )
}

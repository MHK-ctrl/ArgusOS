import type { ReactNode } from 'react'

export interface EmptyStateProps {
  icon?: ReactNode
  title: ReactNode
  description?: ReactNode
  action?: ReactNode
  compact?: boolean
}

/** Empty/zero-data state. Adapted from Freebuff Pro UI's EmptyState. */
export function EmptyState({ icon, title, description, action, compact = false }: EmptyStateProps) {
  return (
    <div className="empty" role="status" style={compact ? { padding: 'var(--fb-space-lg)' } : undefined}>
      {icon ? (
        <div className="empty-well" aria-hidden style={compact ? { width: 44, height: 44, borderRadius: 14 } : undefined}>
          {icon}
        </div>
      ) : null}
      <h3 style={{ fontSize: compact ? 'var(--fb-text-body)' : undefined }}>{title}</h3>
      {description ? <p>{description}</p> : null}
      {action ? <div className="row-tight" style={{ marginTop: 'var(--fb-space-xs)' }}>{action}</div> : null}
    </div>
  )
}

export function Skeleton({ width = '100%', height = 14 }: { width?: number | string; height?: number | string }) {
  return <div className="skeleton" aria-hidden style={{ width, height }} />
}

export function LoadingRows({ rows = 3 }: { rows?: number }) {
  return (
    <div className="stack" aria-busy="true" aria-live="polite">
      {Array.from({ length: rows }).map((_, index) => (
        <Skeleton key={index} height={index === 0 ? 18 : 12} width={index === 0 ? '55%' : `${75 - index * 8}%`} />
      ))}
    </div>
  )
}

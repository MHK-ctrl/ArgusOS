import type { HTMLAttributes, ReactNode } from 'react'

export interface CardProps extends HTMLAttributes<HTMLDivElement> {
  hover?: boolean
  padded?: boolean
}

/** Surface container. Adapted from Freebuff Pro UI's card language. */
export function Card({ hover = false, padded = false, className, children, ...rest }: CardProps) {
  return (
    <div
      className={['card', padded ? 'card-pad' : '', className].filter(Boolean).join(' ')}
      data-hover={hover || undefined}
      {...rest}
    >
      {children}
    </div>
  )
}

export function CardHead({
  title,
  subtitle,
  actions,
}: {
  title: ReactNode
  subtitle?: ReactNode
  actions?: ReactNode
}) {
  return (
    <div className="card-head">
      <div style={{ minWidth: 0 }}>
        <div className="card-title truncate">{title}</div>
        {subtitle ? <div className="caption muted">{subtitle}</div> : null}
      </div>
      {actions ? <div className="row-tight" style={{ marginLeft: 'auto' }}>{actions}</div> : null}
    </div>
  )
}

export function CardBody({ children, className }: { children: ReactNode; className?: string }) {
  return <div className={['card-body', className].filter(Boolean).join(' ')}>{children}</div>
}

export function Stat({ value, label }: { value: ReactNode; label: ReactNode }) {
  return (
    <div className="stat">
      <div className="stat-value">{value}</div>
      <div className="stat-label">{label}</div>
    </div>
  )
}

export function Divider() {
  return <div className="divider" role="presentation" />
}

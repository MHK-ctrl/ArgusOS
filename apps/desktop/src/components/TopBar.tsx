import { Moon, Sun, TriangleAlert } from 'lucide-react'
import { Badge } from './Badge'
import { IconButton } from './Button'
import { Shortcut } from './Kbd'

export interface TopBarProps {
  title: string
  crumb?: string
  theme: 'dark' | 'light'
  onToggleTheme: () => void
  onOpenPalette: () => void
  preview: boolean
  offlineHint?: string | null
}

export function TopBar({ title, crumb, theme, onToggleTheme, onOpenPalette, preview, offlineHint }: TopBarProps) {
  return (
    <div className="topbar">
      <div className="drag-region" data-tauri-drag-region />
      <div className="topbar-title">{title}</div>
      {crumb ? <div className="topbar-crumb">/ {crumb}</div> : null}
      <div className="topbar-spacer" />
      {offlineHint ? (
        <Badge tone="warning">
          <TriangleAlert size={12} aria-hidden /> {offlineHint}
        </Badge>
      ) : null}
      {preview ? <Badge tone="warning" dot>Browser preview</Badge> : null}
      <button type="button" className="btn" data-variant="outline" data-size="sm" onClick={onOpenPalette}>
        Quick actions <Shortcut keys="Mod+K" />
      </button>
      <IconButton label={`Switch to ${theme === 'dark' ? 'light' : 'dark'} theme`} onClick={onToggleTheme}>
        {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
      </IconButton>
    </div>
  )
}

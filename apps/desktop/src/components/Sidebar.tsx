import {
  Activity,
  Brain,
  Boxes,
  Command,
  FolderKanban,
  PanelLeftClose,
  PanelLeftOpen,
  Search,
  Settings,
  ShieldCheck,
  Sparkles,
  Users,
} from 'lucide-react'
import { IconButton } from './Button'
import { Kbd } from './Kbd'
import { SCREENS, type ScreenId } from '../lib/screens'

const ICONS: Record<ScreenId, typeof Command> = {
  command: Command,
  search: Search,
  projects: FolderKanban,
  agents: Users,
  memory: Brain,
  models: Boxes,
  activity: Activity,
  settings: Settings,
}

export interface SidebarProps {
  active: ScreenId
  onNavigate: (id: ScreenId) => void
  collapsed: boolean
  onToggle: () => void
  preview: boolean
  providers: number
  folders: number
  onOpenPalette: () => void
}

export function Sidebar({
  active,
  onNavigate,
  collapsed,
  onToggle,
  preview,
  providers,
  folders,
  onOpenPalette,
}: SidebarProps) {
  return (
    <aside className="sidebar" aria-label="Primary">
      <div className="brand">
        <div className="brand-mark" aria-hidden>
          <Sparkles size={17} strokeWidth={2.2} />
        </div>
        <div style={{ minWidth: 0 }}>
          <div className="brand-name">ArgusOS</div>
          <div className="brand-sub">local-first AI workspace</div>
        </div>
      </div>

      <button
        type="button"
        className="nav-item"
        onClick={onOpenPalette}
        aria-label="Open command palette"
        title="Command palette"
      >
        <Search size={16} aria-hidden />
        <span>Search</span>
        <Kbd style={{ marginLeft: 'auto' }}>⌘K</Kbd>
      </button>

      <nav className="nav" aria-label="Sections">
        <div className="nav-label">Workspace</div>
        {SCREENS.map((screen) => {
          const Icon = ICONS[screen.id]
          return (
            <button
              key={screen.id}
              type="button"
              className="nav-item"
              aria-current={active === screen.id ? 'page' : undefined}
              onClick={() => onNavigate(screen.id)}
              title={screen.hint}
            >
              <Icon size={16} aria-hidden />
              <span>{screen.label}</span>
            </button>
          )
        })}
      </nav>

      <div className="sidebar-foot">
        <div className="sidebar-status">
          <ShieldCheck size={13} aria-hidden />
          <span>
            {providers <= 1 ? 'Offline only' : `${providers} providers`} · {folders} folder
            {folders === 1 ? '' : 's'}
          </span>
        </div>
        {preview ? (
          <div className="sidebar-status" style={{ color: 'var(--fb-color-warning)' }}>
            <span className="dot" data-tone="warn" aria-hidden />
            <span>Preview data</span>
          </div>
        ) : null}
        <div className="sidebar-status">
          <IconButton label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'} onClick={onToggle}>
            {collapsed ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
          </IconButton>
          <span>Version 0.1.0</span>
        </div>
      </div>
    </aside>
  )
}

import { Component, createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from 'react'
import { isDesktop, onArgusEvent } from './lib/api'
import { api } from './lib/api'
import { SCREENS, isScreenId, screenLabel, type ScreenId } from './lib/screens'
import type { StatusSnapshot } from './lib/types'
import { Sidebar } from './components/Sidebar'
import { TopBar } from './components/TopBar'
import { CommandPalette } from './components/CommandPalette'
import { Notice } from './components/Notice'
import { LoadingRows } from './components/EmptyState'
import { CommandCenter } from './screens/CommandCenter'
import { NeuralSearch } from './screens/NeuralSearch'
import { Projects } from './screens/Projects'
import { Agents } from './screens/Agents'
import { MemoryScreen } from './screens/Memory'
import { Models } from './screens/Models'
import { ActivityScreen } from './screens/Activity'
import { Settings } from './screens/Settings'

export interface ScreenProps {
  status: StatusSnapshot
  refreshStatus: () => Promise<void>
  navigate: (id: ScreenId) => void
}

const AppContext = createContext<{ status: StatusSnapshot | null; refreshStatus: () => Promise<void>; navigate: (id: ScreenId) => void; preview: boolean }>({
  status: null,
  refreshStatus: async () => undefined,
  navigate: () => undefined,
  preview: !isDesktop,
})

export function useApp() {
  return useContext(AppContext)
}

type ThemeChoice = 'system' | 'dark' | 'light'

function resolveTheme(choice: ThemeChoice): 'dark' | 'light' {
  if (choice === 'dark' || choice === 'light') return choice
  return window.matchMedia?.('(prefers-color-scheme: light)').matches ? 'light' : 'dark'
}

class ErrorBoundary extends Component<{ children: ReactNode }, { error: Error | null }> {
  state = { error: null as Error | null }

  static getDerivedStateFromError(error: Error) {
    return { error }
  }

  render() {
    if (this.state.error) {
      return (
        <div className="content">
          <div className="page">
            <h1>This screen crashed</h1>
            <p className="page-sub">
              The rest of ArgusOS is unaffected. Details: <span className="mono-wrap">{this.state.error.message}</span>
            </p>
            <button className="btn" data-variant="outline" onClick={() => this.setState({ error: null })}>
              Try again
            </button>
          </div>
        </div>
      )
    }
    return this.props.children
  }
}

export function App() {
  const [status, setStatus] = useState<StatusSnapshot | null>(null)
  const [statusError, setStatusError] = useState<string | null>(null)
  const [screen, setScreen] = useState<ScreenId>(() => {
    const hash = window.location.hash.replace('#', '')
    return isScreenId(hash) ? hash : 'command'
  })
  const [collapsed, setCollapsed] = useState(false)
  const [paletteOpen, setPaletteOpen] = useState(false)
  const [themeChoice, setThemeChoice] = useState<ThemeChoice>(() => {
    const stored = window.localStorage.getItem('argus.theme')
    return stored === 'dark' || stored === 'light' ? stored : 'system'
  })
  const [resolvedTheme, setResolvedTheme] = useState<'dark' | 'light'>(() => resolveTheme('system'))
  const [offline, setOffline] = useState(!navigator.onLine)
  const [banner, setBanner] = useState<{ tone: 'warning' | 'danger' | 'success'; message: string } | null>(null)

  const refreshStatus = useCallback(async () => {
    try {
      const next = await api.status()
      setStatus(next)
      setStatusError(null)
    } catch (error) {
      setStatusError(error instanceof Error ? error.message : 'Could not read status')
    }
  }, [])

  useEffect(() => {
    void refreshStatus()
  }, [refreshStatus])

  // Theme: explicit choice wins, otherwise follow the OS.
  useEffect(() => {
    const apply = () => {
      const next = resolveTheme(themeChoice)
      setResolvedTheme(next)
      document.documentElement.dataset.theme = next
    }
    apply()
    window.localStorage.setItem('argus.theme', themeChoice)
    if (themeChoice !== 'system') return
    const media = window.matchMedia('(prefers-color-scheme: light)')
    media.addEventListener('change', apply)
    return () => media.removeEventListener('change', apply)
  }, [themeChoice])

  // Offline is informational only: the app is local-first.
  useEffect(() => {
    const online = () => setOffline(false)
    const offlineHandler = () => setOffline(true)
    window.addEventListener('online', online)
    window.addEventListener('offline', offlineHandler)
    return () => {
      window.removeEventListener('online', online)
      window.removeEventListener('offline', offlineHandler)
    }
  }, [])

  const navigate = useCallback((id: ScreenId) => {
    setScreen(id)
    window.location.hash = id
  }, [])

  useEffect(() => {
    const onHash = () => {
      const hash = window.location.hash.replace('#', '')
      if (isScreenId(hash)) setScreen(hash)
    }
    window.addEventListener('hashchange', onHash)
    return () => window.removeEventListener('hashchange', onHash)
  }, [])

  // Runtime events: refresh derived state, surface notices.
  useEffect(() => {
    let dispose: (() => void) | undefined
    void onArgusEvent((event) => {
      if (event.type === 'indexFinished') {
        void refreshStatus()
        setBanner({
          tone: 'success',
          message: `Indexed: ${event.added} added, ${event.updated} updated, ${event.removed} removed, ${event.skipped} skipped (${event.durationMs} ms).`,
        })
      } else if (event.type === 'notice') {
        setBanner({ tone: event.level === 'error' ? 'danger' : 'warning', message: event.message })
      }
    }).then((unlisten) => {
      dispose = unlisten
    })
    return () => dispose?.()
  }, [refreshStatus])

  // ⌘K opens the palette; ⌘1…8 jumps between sections.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey
      if (!mod) return
      if (event.key.toLowerCase() === 'k') {
        event.preventDefault()
        setPaletteOpen((open) => !open)
        return
      }
      const index = Number.parseInt(event.key, 10)
      if (index >= 1 && index <= SCREENS.length) {
        event.preventDefault()
        navigate(SCREENS[index - 1]!.id)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [navigate])

  const onIndexAll = useCallback(() => {
    void api
      .indexAll()
      .then(() => setBanner({ tone: 'success', message: 'Indexing started in the background.' }))
      .catch((error: unknown) =>
        setBanner({ tone: 'danger', message: error instanceof Error ? error.message : 'Indexing failed' }),
      )
  }, [])

  const contextValue = useMemo(
    () => ({ status, refreshStatus, navigate, preview: !isDesktop }),
    [status, refreshStatus, navigate],
  )

  const content = (() => {
    if (!status) {
      return (
        <div className="page">
          <div className="page-header">
            <div>
              <h1>{screenLabel(screen)}</h1>
              <p className="page-sub">Opening your local workspace…</p>
            </div>
          </div>
          <div className="card card-pad">
            <LoadingRows rows={4} />
          </div>
        </div>
      )
    }
    const props: ScreenProps = { status, refreshStatus, navigate }
    switch (screen) {
      case 'command':
        return <CommandCenter {...props} />
      case 'search':
        return <NeuralSearch {...props} />
      case 'projects':
        return <Projects {...props} />
      case 'agents':
        return <Agents {...props} />
      case 'memory':
        return <MemoryScreen {...props} />
      case 'models':
        return <Models {...props} />
      case 'activity':
        return <ActivityScreen {...props} />
      case 'settings':
        return <Settings {...props} themeChoice={themeChoice} setThemeChoice={setThemeChoice} />
      default:
        return null
    }
  })()

  return (
    <AppContext.Provider value={contextValue}>
      <a className="skip-link" href="#main">
        Skip to content
      </a>
      <div className="app-shell" data-collapsed={collapsed}>
        <Sidebar
          active={screen}
          onNavigate={navigate}
          collapsed={collapsed}
          onToggle={() => setCollapsed((value) => !value)}
          preview={!isDesktop}
          providers={status?.providers ?? 0}
          folders={status?.folders ?? 0}
          onOpenPalette={() => setPaletteOpen(true)}
        />
        <div className="main">
          <TopBar
            title={screenLabel(screen)}
            crumb={isDesktop ? 'local' : 'preview'}
            theme={resolvedTheme}
            onToggleTheme={() => setThemeChoice(resolvedTheme === 'dark' ? 'light' : 'dark')}
            onOpenPalette={() => setPaletteOpen(true)}
            preview={!isDesktop}
            offlineHint={offline ? 'Offline — local features still work' : null}
          />
          <main className="content" id="main" tabIndex={-1}>
            {statusError ? (
              <div className="page">
                <Notice tone="danger" title="ArgusOS could not read its local state">
                  {statusError}
                </Notice>
              </div>
            ) : null}
            {banner ? (
              <div className="page" style={{ paddingBottom: 0 }}>
                <Notice tone={banner.tone} action={<button className="btn" data-variant="ghost" data-size="sm" onClick={() => setBanner(null)}>Dismiss</button>}>
                  {banner.message}
                </Notice>
              </div>
            ) : null}
            <ErrorBoundary key={screen}>{content}</ErrorBoundary>
          </main>
        </div>
      </div>
      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        onNavigate={navigate}
        onIndexAll={onIndexAll}
      />
    </AppContext.Provider>
  )
}

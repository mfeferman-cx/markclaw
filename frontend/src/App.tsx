import { useState, useEffect } from 'react'
import './App.css'
import Overview from './pages/Overview'
import Skills from './pages/Skills'
import Channels from './pages/Channels'
import Settings from './pages/Settings'

type Page = 'overview' | 'skills' | 'channels' | 'settings'

interface NavItem {
  id: Page
  label: string
  icon: string
}

const navItems: NavItem[] = [
  { id: 'overview', label: 'Overview', icon: '📊' },
  { id: 'skills', label: 'Skills', icon: '⚡' },
  { id: 'channels', label: 'Channels', icon: '💬' },
  { id: 'settings', label: 'Settings', icon: '⚙️' },
]

interface ApiStatus {
  connected: boolean
  version: string
  uptime: number
}

function App() {
  const [activePage, setActivePage] = useState<Page>('overview')
  const [apiStatus, setApiStatus] = useState<ApiStatus>({ connected: false, version: '0.1.0', uptime: 0 })
  const [lastUpdate, setLastUpdate] = useState<Date>(new Date())

  useEffect(() => {
    const fetchStatus = async () => {
      try {
        const res = await fetch('/api/health')
        const data = await res.json()
        setApiStatus({
          connected: true,
          version: data.version || '0.1.0',
          uptime: data.uptime || 0,
        })
      } catch {
        setApiStatus(prev => ({ ...prev, connected: false }))
      }
    }

    fetchStatus()
    const interval = setInterval(fetchStatus, 10000)
    return () => clearInterval(interval)
  }, [])

  useEffect(() => {
    setLastUpdate(new Date())
  }, [activePage])

  const renderPage = () => {
    switch (activePage) {
      case 'overview':
        return <Overview apiStatus={apiStatus} />
      case 'skills':
        return <Skills />
      case 'channels':
        return <Channels />
      case 'settings':
        return <Settings />
      default:
        return <Overview apiStatus={apiStatus} />
    }
  }

  return (
    <div className="flex min-h-screen bg-slate-900">
      {/* Sidebar */}
      <aside className="w-64 bg-slate-950 border-r border-slate-800 flex flex-col">
        <div className="p-6 border-b border-slate-800">
          <h1 className="text-xl font-bold text-white flex items-center gap-2">
            <span className="text-2xl">🦀</span>
            MarkClaw
          </h1>
          <p className="text-slate-400 text-sm mt-1">AI Agent OS</p>
        </div>

        <nav className="flex-1 p-4">
          <ul className="space-y-2">
            {navItems.map((item) => (
              <li key={item.id}>
                <button
                  onClick={() => setActivePage(item.id)}
                  className={`w-full flex items-center gap-3 px-4 py-3 rounded-lg transition-all duration-200 ${
                    activePage === item.id
                      ? 'bg-slate-800 text-white'
                      : 'text-slate-400 hover:bg-slate-800/50 hover:text-white'
                  }`}
                >
                  <span className="text-lg">{item.icon}</span>
                  <span className="font-medium">{item.label}</span>
                </button>
              </li>
            ))}
          </ul>
        </nav>

        <div className="p-4 border-t border-slate-800">
          <div className="flex items-center gap-2 text-sm">
            <span
              className={`w-2 h-2 rounded-full ${
                apiStatus.connected ? 'bg-green-500' : 'bg-red-500'
              }`}
            />
            <span className="text-slate-400">
              {apiStatus.connected ? 'Connected' : 'Disconnected'}
            </span>
          </div>
          <p className="text-xs text-slate-500 mt-1">
            v{apiStatus.version}
          </p>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 bg-slate-50">
        <div className="p-8">
          <header className="mb-8 flex items-center justify-between">
            <div>
              <h2 className="text-2xl font-bold text-slate-900">
                {navItems.find(n => n.id === activePage)?.label}
              </h2>
              <p className="text-slate-500 mt-1">
                Last updated: {lastUpdate.toLocaleTimeString()}
              </p>
            </div>
          </header>

          <div className="animate-fade-in">
            {renderPage()}
          </div>
        </div>
      </main>
    </div>
  )
}

export default App
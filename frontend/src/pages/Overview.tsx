interface ApiStatus {
  connected: boolean
  version: string
  uptime: number
}

interface StatCard {
  title: string
  value: string | number
  icon: string
  trend?: string
  trendUp?: boolean
}

export default function Overview({ apiStatus }: { apiStatus: ApiStatus }) {
  const stats: StatCard[] = [
    { title: 'API Status', value: apiStatus.connected ? 'Online' : 'Offline', icon: '✅', trendUp: apiStatus.connected },
    { title: 'Active Sessions', value: 0, icon: '👥' },
    { title: 'Skills Running', value: 0, icon: '⚡' },
    { title: 'Channels Active', value: 0, icon: '💬' },
  ]

  const agentHealth = {
    memory: { used: 45, total: 128, label: 'Memory' },
    cpu: { used: 12, label: 'CPU' },
    uptime: { value: apiStatus.uptime, label: 'Uptime' },
  }

  return (
    <div className="space-y-6">
      {/* Stats Grid */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        {stats.map((stat, index) => (
          <div
            key={index}
            className="bg-white rounded-xl p-6 shadow-sm border border-slate-200"
          >
            <div className="flex items-center justify-between">
              <div>
                <p className="text-slate-500 text-sm font-medium">{stat.title}</p>
                <p className="text-2xl font-bold text-slate-900 mt-2">{stat.value}</p>
              </div>
              <span className="text-3xl">{stat.icon}</span>
            </div>
            {stat.trend && (
              <p className={`text-sm mt-2 ${stat.trendUp ? 'text-green-600' : 'text-red-600'}`}>
                {stat.trend}
              </p>
            )}
          </div>
        ))}
      </div>

      {/* Agent Health */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-slate-200">
        <h3 className="text-lg font-semibold text-slate-900 mb-6">Agent Health</h3>
        
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          {/* Memory */}
          <div className="space-y-2">
            <div className="flex justify-between text-sm">
              <span className="text-slate-600">{agentHealth.memory.label}</span>
              <span className="text-slate-900 font-medium">
                {agentHealth.memory.used}MB / {agentHealth.memory.total}MB
              </span>
            </div>
            <div className="h-2 bg-slate-200 rounded-full overflow-hidden">
              <div
                className="h-full bg-blue-500 rounded-full"
                style={{ width: `${(agentHealth.memory.used / agentHealth.memory.total) * 100}%` }}
              />
            </div>
          </div>

          {/* CPU */}
          <div className="space-y-2">
            <div className="flex justify-between text-sm">
              <span className="text-slate-600">{agentHealth.cpu.label}</span>
              <span className="text-slate-900 font-medium">{agentHealth.cpu.used}%</span>
            </div>
            <div className="h-2 bg-slate-200 rounded-full overflow-hidden">
              <div
                className="h-full bg-green-500 rounded-full"
                style={{ width: `${agentHealth.cpu.used}%` }}
              />
            </div>
          </div>

          {/* Uptime */}
          <div className="flex flex-col justify-center">
            <span className="text-slate-600 text-sm">{agentHealth.uptime.label}</span>
            <span className="text-2xl font-bold text-slate-900">
              {apiStatus.uptime > 0 ? `${Math.floor(apiStatus.uptime / 3600)}h` : '--'}
            </span>
          </div>
        </div>
      </div>

      {/* Quick Actions */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-slate-200">
        <h3 className="text-lg font-semibold text-slate-900 mb-4">Quick Actions</h3>
        <div className="flex flex-wrap gap-3">
          <button className="px-4 py-2 bg-slate-900 text-white rounded-lg hover:bg-slate-800 transition-colors text-sm font-medium">
            Restart Agent
          </button>
          <button className="px-4 py-2 bg-slate-100 text-slate-700 rounded-lg hover:bg-slate-200 transition-colors text-sm font-medium">
            Clear Cache
          </button>
          <button className="px-4 py-2 bg-slate-100 text-slate-700 rounded-lg hover:bg-slate-200 transition-colors text-sm font-medium">
            View Logs
          </button>
        </div>
      </div>
    </div>
  )
}
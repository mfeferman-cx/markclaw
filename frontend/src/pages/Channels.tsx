import { useState, useEffect } from 'react'

interface Channel {
  id: string
  name: string
  type: string
  status: 'connected' | 'disconnected' | 'error'
  messagesToday: number
}

export default function Channels() {
  const [channels, setChannels] = useState<Channel[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    fetchChannels()
  }, [])

  const fetchChannels = async () => {
    try {
      const res = await fetch('/api/channels')
      const data = await res.json()
      if (data.success && data.data) {
        setChannels(data.data)
      }
    } catch (err) {
      console.error('Failed to fetch channels:', err)
    } finally {
      setLoading(false)
    }
  }

  const getChannelIcon = (type: string) => {
    switch (type.toLowerCase()) {
      case 'whatsapp': return '📱'
      case 'telegram': return '✈️'
      case 'discord': return '🎮'
      case 'slack': return '💼'
      case 'email': return '📧'
      default: return '💬'
    }
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-slate-500">Loading channels...</div>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <p className="text-slate-600">
          Connected messaging channels and communication platforms
        </p>
        <button
          onClick={fetchChannels}
          className="px-4 py-2 bg-slate-900 text-white rounded-lg hover:bg-slate-800 transition-colors text-sm font-medium"
        >
          Refresh
        </button>
      </div>

      {/* Channels Grid */}
      {channels.length === 0 ? (
        <div className="bg-white rounded-xl p-12 shadow-sm border border-slate-200 text-center">
          <span className="text-4xl block mb-4">💬</span>
          <h3 className="text-lg font-semibold text-slate-900 mb-2">No Channels Connected</h3>
          <p className="text-slate-500 mb-6">
            Connect a channel to start receiving and sending messages.
          </p>
          <div className="flex justify-center gap-4">
            <button className="px-4 py-2 bg-green-500 text-white rounded-lg hover:bg-green-600 transition-colors text-sm font-medium">
              Connect WhatsApp
            </button>
            <button className="px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors text-sm font-medium">
              Connect Telegram
            </button>
            <button className="px-4 py-2 bg-indigo-500 text-white rounded-lg hover:bg-indigo-600 transition-colors text-sm font-medium">
              Connect Discord
            </button>
          </div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {channels.map((channel, index) => (
            <div
              key={index}
              className="bg-white rounded-xl p-6 shadow-sm border border-slate-200"
            >
              <div className="flex items-start justify-between mb-4">
                <div className="flex items-center gap-3">
                  <span className="text-3xl">{getChannelIcon(channel.type)}</span>
                  <div>
                    <h3 className="font-semibold text-slate-900">{channel.name}</h3>
                    <p className="text-sm text-slate-500">{channel.type}</p>
                  </div>
                </div>
              </div>

              <div className="space-y-3 pt-4 border-t border-slate-100">
                <div className="flex items-center justify-between">
                  <span className="text-sm text-slate-500">Status</span>
                  <span
                    className={`px-2 py-1 text-xs font-medium rounded-full ${
                      channel.status === 'connected'
                        ? 'bg-green-100 text-green-700'
                        : channel.status === 'error'
                        ? 'bg-red-100 text-red-700'
                        : 'bg-slate-100 text-slate-600'
                    }`}
                  >
                    {channel.status}
                  </span>
                </div>
                <div className="flex items-center justify-between">
                  <span className="text-sm text-slate-500">Messages Today</span>
                  <span className="font-medium text-slate-900">{channel.messagesToday}</span>
                </div>
              </div>

              <div className="flex gap-2 mt-4">
                <button className="flex-1 px-3 py-2 bg-slate-100 text-slate-700 rounded-lg hover:bg-slate-200 transition-colors text-sm font-medium">
                  Configure
                </button>
                <button className="px-3 py-2 bg-red-50 text-red-600 rounded-lg hover:bg-red-100 transition-colors text-sm font-medium">
                  Disconnect
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Available Integrations */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-slate-200">
        <h3 className="text-lg font-semibold text-slate-900 mb-4">Available Integrations</h3>
        <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
          {['WhatsApp', 'Telegram', 'Discord', 'Slack', 'SMS', 'Email'].map((platform) => (
            <div
              key={platform}
              className="flex flex-col items-center p-4 rounded-lg border border-slate-200 hover:border-slate-400 hover:bg-slate-50 transition-colors cursor-pointer"
            >
              <span className="text-2xl mb-2">{getChannelIcon(platform)}</span>
              <span className="text-sm font-medium text-slate-700">{platform}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
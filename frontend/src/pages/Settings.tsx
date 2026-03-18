import { useState } from 'react'

interface ConfigField {
  key: string
  label: string
  value: string
  type: 'text' | 'password' | 'number'
  description?: string
}

export default function Settings() {
  const [configs, setConfigs] = useState<ConfigField[]>([
    { key: 'OLLAMA_URL', label: 'Ollama URL', value: 'http://localhost:11434', type: 'text', description: 'URL for the Ollama API server' },
    { key: 'DEFAULT_MODEL', label: 'Default Model', value: 'llama3.2', type: 'text', description: 'Default AI model to use' },
    { key: 'MARKCLAW_DATA', label: 'Data Directory', value: './data', type: 'text', description: 'Directory for local data storage' },
    { key: 'API_KEY', label: 'API Key', value: '', type: 'password', description: 'Optional API key for external services' },
  ])

  const [saving, setSaving] = useState(false)
  const [saved, setSaved] = useState(false)

  const updateConfig = (key: string, value: string) => {
    setConfigs(prev => prev.map(c => c.key === key ? { ...c, value } : c))
    setSaved(false)
  }

  const handleSave = async () => {
    setSaving(true)
    // In a real app, this would save to the backend
    await new Promise(resolve => setTimeout(resolve, 1000))
    setSaving(false)
    setSaved(true)
    setTimeout(() => setSaved(false), 3000)
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <p className="text-slate-600">
          Configure MarkClaw settings and API keys
        </p>
        <button
          onClick={handleSave}
          disabled={saving}
          className="px-4 py-2 bg-slate-900 text-white rounded-lg hover:bg-slate-800 transition-colors text-sm font-medium disabled:opacity-50"
        >
          {saving ? 'Saving...' : saved ? 'Saved!' : 'Save Changes'}
        </button>
      </div>

      {/* API Configuration */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-slate-200">
        <h3 className="text-lg font-semibold text-slate-900 mb-4">API Configuration</h3>
        
        <div className="space-y-4">
          {configs.map((config) => (
            <div key={config.key} className="space-y-2">
              <label className="block text-sm font-medium text-slate-700">
                {config.label}
              </label>
              <input
                type={config.type}
                value={config.value}
                onChange={(e) => updateConfig(config.key, e.target.value)}
                className="w-full px-4 py-2 border border-slate-300 rounded-lg focus:ring-2 focus:ring-slate-500 focus:border-transparent text-slate-900"
              />
              {config.description && (
                <p className="text-xs text-slate-500">{config.description}</p>
              )}
            </div>
          ))}
        </div>
      </div>

      {/* Model Selection */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-slate-200">
        <h3 className="text-lg font-semibold text-slate-900 mb-4">Model Selection</h3>
        
        <div className="space-y-3">
          {[
            { id: 'llama3.2', name: 'Llama 3.2', provider: 'Ollama', context: '128K' },
            { id: 'qwen2.5', name: 'Qwen 2.5', provider: 'Ollama', context: '128K' },
            { id: 'mistral', name: 'Mistral', provider: 'Ollama', context: '128K' },
          ].map((model) => (
            <label
              key={model.id}
              className="flex items-center justify-between p-4 rounded-lg border border-slate-200 hover:bg-slate-50 cursor-pointer transition-colors"
            >
              <div className="flex items-center gap-3">
                <input
                  type="radio"
                  name="model"
                  value={model.id}
                  defaultChecked={model.id === 'llama3.2'}
                  className="w-4 h-4 text-slate-900"
                />
                <div>
                  <p className="font-medium text-slate-900">{model.name}</p>
                  <p className="text-sm text-slate-500">{model.provider} • Context: {model.context}</p>
                </div>
              </div>
              <span className="text-sm text-slate-400">{model.id}</span>
            </label>
          ))}
        </div>
      </div>

      {/* Danger Zone */}
      <div className="bg-white rounded-xl p-6 shadow-sm border border-red-200">
        <h3 className="text-lg font-semibold text-red-600 mb-4">Danger Zone</h3>
        
        <div className="space-y-4">
          <div className="flex items-center justify-between p-4 bg-red-50 rounded-lg">
            <div>
              <p className="font-medium text-slate-900">Clear All Data</p>
              <p className="text-sm text-slate-500">Remove all stored memories and session data</p>
            </div>
            <button className="px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 transition-colors text-sm font-medium">
              Clear Data
            </button>
          </div>
          
          <div className="flex items-center justify-between p-4 bg-red-50 rounded-lg">
            <div>
              <p className="font-medium text-slate-900">Reset Configuration</p>
              <p className="text-sm text-slate-500">Reset all settings to default values</p>
            </div>
            <button className="px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700 transition-colors text-sm font-medium">
              Reset
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}
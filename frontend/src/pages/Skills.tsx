import { useState, useEffect } from 'react'

interface Skill {
  name: string
  description: string
  version: string
  status: 'active' | 'paused' | 'inactive'
}

export default function Skills() {
  const [skills, setSkills] = useState<Skill[]>([])
  const [loading, setLoading] = useState(true)
  const [activating, setActivating] = useState<string | null>(null)

  useEffect(() => {
    fetchSkills()
  }, [])

  const fetchSkills = async () => {
    try {
      const res = await fetch('/api/skills')
      const data = await res.json()
      if (data.success && data.data) {
        setSkills(data.data.map((s: any) => ({
          ...s,
          status: 'inactive' as const
        })))
      }
    } catch (err) {
      console.error('Failed to fetch skills:', err)
    } finally {
      setLoading(false)
    }
  }

  const toggleSkill = async (skillName: string, action: 'activate' | 'pause') => {
    setActivating(skillName)
    try {
      const res = await fetch(`/api/skills/${skillName}/${action}`, { method: 'POST' })
      const data = await res.json()
      if (data.success) {
        setSkills(prev => prev.map(s => 
          s.name === skillName 
            ? { ...s, status: action === 'activate' ? 'active' : 'paused' }
            : s
        ))
      }
    } catch (err) {
      console.error(`Failed to ${action} skill:`, err)
    } finally {
      setActivating(null)
    }
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-slate-500">Loading skills...</div>
      </div>
    )
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <p className="text-slate-600">
          Manage and monitor your AI agent skills
        </p>
        <button
          onClick={fetchSkills}
          className="px-4 py-2 bg-slate-900 text-white rounded-lg hover:bg-slate-800 transition-colors text-sm font-medium"
        >
          Refresh
        </button>
      </div>

      {/* Skills Grid */}
      {skills.length === 0 ? (
        <div className="bg-white rounded-xl p-12 shadow-sm border border-slate-200 text-center">
          <span className="text-4xl block mb-4">⚡</span>
          <h3 className="text-lg font-semibold text-slate-900 mb-2">No Skills Loaded</h3>
          <p className="text-slate-500">Skills will appear here once registered with the agent.</p>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {skills.map((skill, index) => (
            <div
              key={index}
              className="bg-white rounded-xl p-6 shadow-sm border border-slate-200"
            >
              <div className="flex items-start justify-between mb-4">
                <div>
                  <h3 className="font-semibold text-slate-900">{skill.name}</h3>
                  <p className="text-sm text-slate-500 mt-1">{skill.description}</p>
                </div>
                <span
                  className={`px-2 py-1 text-xs font-medium rounded-full ${
                    skill.status === 'active'
                      ? 'bg-green-100 text-green-700'
                      : skill.status === 'paused'
                      ? 'bg-yellow-100 text-yellow-700'
                      : 'bg-slate-100 text-slate-600'
                  }`}
                >
                  {skill.status}
                </span>
              </div>

              <div className="flex items-center justify-between pt-4 border-t border-slate-100">
                <span className="text-sm text-slate-500">v{skill.version}</span>
                <div className="flex gap-2">
                  {skill.status !== 'active' && (
                    <button
                      onClick={() => toggleSkill(skill.name, 'activate')}
                      disabled={activating === skill.name}
                      className="px-3 py-1.5 bg-green-600 text-white text-sm rounded-lg hover:bg-green-700 transition-colors disabled:opacity-50"
                    >
                      {activating === skill.name ? '...' : 'Activate'}
                    </button>
                  )}
                  {skill.status === 'active' && (
                    <button
                      onClick={() => toggleSkill(skill.name, 'pause')}
                      disabled={activating === skill.name}
                      className="px-3 py-1.5 bg-yellow-600 text-white text-sm rounded-lg hover:bg-yellow-700 transition-colors disabled:opacity-50"
                    >
                      {activating === skill.name ? '...' : 'Pause'}
                    </button>
                  )}
                </div>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Add Skill Card */}
      <div className="bg-white rounded-xl p-6 shadow-sm border-2 border-dashed border-slate-300">
        <div className="flex items-center justify-center gap-3 text-slate-500">
          <span className="text-2xl">+</span>
          <span className="font-medium">Add New Skill</span>
        </div>
      </div>
    </div>
  )
}
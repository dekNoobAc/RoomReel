import { useCallback, useEffect, useRef, useState } from 'react'
import { runPipelineUpload, runPipelineUrl, getJob, API_BASE } from './api'

const assetUrl = (path: string) =>
  path.startsWith('http') ? path : `${API_BASE}/${path.replace(/^\//, '')}`
import type { JobResponse } from './types'

type AppState = 'idle' | 'running' | 'done' | 'failed'
const POLL_INTERVAL_MS = 2500

// Agent pipeline steps shown during progress
const AGENT_STEPS = [
  { label: 'Room Analysis',    icon: '🔍' },
  { label: 'Persona Design',   icon: '👤' },
  { label: 'Interior Design',  icon: '🎨' },
  { label: 'AI Room Staging',  icon: '🏠' },
  { label: 'Story Writing',    icon: '📖' },
  { label: 'Voice Synthesis',  icon: '🎙️' },
  { label: 'Video Generation', icon: '🎬' },
  { label: 'Social Publishing',icon: '📱' },
  { label: 'Final Render',     icon: '✨' },
]

export default function App() {
  const [appState, setAppState] = useState<AppState>('idle')
  const [job, setJob] = useState<JobResponse | null>(null)
  const [dragOver, setDragOver] = useState(false)
  const [urlInput, setUrlInput] = useState('')
  const [urlLoading, setUrlLoading] = useState(false)
  const fileInputRef = useRef<HTMLInputElement>(null)
  const pollTimer = useRef<ReturnType<typeof setInterval> | null>(null)

  const startPolling = useCallback((jobId: string) => {
    setAppState('running')
    pollTimer.current = setInterval(async () => {
      try {
        const j = await getJob(jobId)
        setJob(j)
        if (j.status === 'done') { setAppState('done'); clearInterval(pollTimer.current!) }
        else if (j.status === 'failed') { setAppState('failed'); clearInterval(pollTimer.current!) }
      } catch (err) { console.error('Poll error', err) }
    }, POLL_INTERVAL_MS)
  }, [])

  useEffect(() => () => { if (pollTimer.current) clearInterval(pollTimer.current) }, [])

  const handleFile = useCallback(async (file: File) => {
    try {
      const jobId = await runPipelineUpload(file)
      startPolling(jobId)
    } catch (err) {
      setJob({ job_id: '', status: 'failed', message: '', progress: 0, total: 0, error: String(err) })
      setAppState('failed')
    }
  }, [startPolling])

  const onFileInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (file) handleFile(file)
  }

  const onDrop = (e: React.DragEvent) => {
    e.preventDefault(); setDragOver(false)
    const file = e.dataTransfer.files[0]
    if (file) handleFile(file)
  }

  const onUrlSubmit = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!urlInput.trim()) return
    setUrlLoading(true)
    try {
      const jobId = await runPipelineUrl(urlInput.trim())
      startPolling(jobId)
    } catch (err) {
      setJob({ job_id: '', status: 'failed', message: '', progress: 0, total: 0, error: String(err) })
      setAppState('failed')
    } finally { setUrlLoading(false) }
  }

  const reset = () => {
    if (pollTimer.current) clearInterval(pollTimer.current)
    setJob(null); setAppState('idle'); setUrlInput('')
  }

  const pct = job && job.total > 0 ? Math.round((job.progress / job.total) * 100) : 0
  const busy = appState === 'running' || urlLoading

  return (
    <div className="app">
      {/* ── HEADER ── */}
      <header className="header">
        <div className="header-badge">
          <span className="dot" /> AI · Powered by Qwen
        </div>
        <h1>RoomReel</h1>
        <p>Drop a room photo. Eight AI agents stage it, write a story, synthesise a voice, and produce a 15‑second 9:16 reel — ready to post.</p>
        <div className="header-steps">
          {['Upload', 'Analyse', 'Stage', 'Story', 'Voiceover', 'Video', 'Publish'].map((s, i, arr) => (
            <span key={s} style={{ display: 'contents' }}>
              <span className="step-chip">{s}</span>
              {i < arr.length - 1 && <span className="arrow">›</span>}
            </span>
          ))}
        </div>
      </header>

      {/* ── UPLOAD (idle only) ── */}
      {appState === 'idle' && (
        <div className="upload-card">
          <div
            className={`upload-zone${dragOver ? ' drag-over' : ''}`}
            onClick={() => fileInputRef.current?.click()}
            onDragOver={e => { e.preventDefault(); setDragOver(true) }}
            onDragLeave={() => setDragOver(false)}
            onDrop={onDrop}
          >
            <div className="upload-icon-wrap">🏠</div>
            <h3>Drop your room photo here</h3>
            <p>or click to browse from your device</p>
            <span className="hint">JPEG · PNG · up to 20 MB</span>
            <input ref={fileInputRef} type="file" accept="image/*" onChange={onFileInputChange} />
          </div>

          <div className="divider">or paste a URL</div>

          <form className="url-row" onSubmit={onUrlSubmit}>
            <input
              type="url"
              placeholder="https://example.com/living-room.jpg"
              value={urlInput}
              onChange={e => setUrlInput(e.target.value)}
            />
            <button className="btn btn-primary" type="submit" disabled={busy || !urlInput.trim()}>
              {urlLoading ? 'Starting…' : 'Generate Reel'}
            </button>
          </form>
        </div>
      )}

      {/* ── PROGRESS ── */}
      {appState === 'running' && (
        <div className="progress-wrap">
          <div className="progress-card">
            <div className="progress-header">
              <div className="progress-spinner" />
              <div>
                <h3>Generating your reel…</h3>
                <p>{job?.message ?? 'Initialising pipeline'}</p>
              </div>
            </div>
            <div className="progress-track">
              <div className="progress-fill" style={{ width: `${pct}%` }} />
            </div>
            <div className="progress-counts">{job ? `${job.progress} / ${job.total} steps` : ''}</div>

            <div className="agent-steps">
              {AGENT_STEPS.map((s, i) => {
                const current = job ? job.progress : 0
                const stepState = i < current ? 'done' : i === current ? 'active' : 'waiting'
                return (
                  <div key={s.label} className={`agent-step ${stepState}`}>
                    <div className={`step-dot ${stepState}`}>
                      {stepState === 'done' ? '✓' : stepState === 'active' ? s.icon : i + 1}
                    </div>
                    <span className="step-label">{s.label}</span>
                  </div>
                )
              })}
            </div>
          </div>
        </div>
      )}

      {/* ── ERROR ── */}
      {appState === 'failed' && (
        <>
          <div className="error-card">
            <span className="error-icon">⚠️</span>
            <p>{job?.error ?? 'Pipeline failed. Check the backend logs.'}</p>
          </div>
          <div className="reset-row" style={{ marginTop: '1rem' }}>
            <button className="btn-ghost" onClick={reset}>← Try again</button>
          </div>
        </>
      )}

      {/* ── RESULTS ── */}
      {appState === 'done' && job?.result && job.files && (
        <Results job={job} onReset={reset} />
      )}
    </div>
  )
}

/* ══════════════ RESULTS PANEL ══════════════ */

function Results({ job, onReset }: { job: JobResponse; onReset: () => void }) {
  const r = job.result!
  const f = job.files!

  return (
    <div className="results">
      <div className="results-hero">
        <div className="badge-done">✓ Pipeline complete</div>
        <h2>Your RoomReel is ready</h2>
      </div>

      {/* Video + meta side-by-side */}
      <div className="video-section">
        <div className="video-phone">
          <video controls playsInline autoPlay muted loop>
            <source src={assetUrl(f.final_reel)} type="video/mp4" />
            <track kind="subtitles" src={assetUrl(f.subtitles)} srcLang="en" label="English" default />
          </video>
        </div>

        <div className="video-meta">
          {r.persona && (
            <div className="meta-card">
              <div className="meta-label">👤 Target Persona</div>
              <p>{r.persona.persona}</p>
            </div>
          )}
          {r.design && (
            <div className="meta-card">
              <div className="meta-label">🎨 Design Style</div>
              <p style={{ fontWeight: 600, marginBottom: '0.4rem' }}>{r.design.style}</p>
              <div className="tag-row">
                {r.design.palette.map(c => <span key={c} className="tag">{c}</span>)}
              </div>
            </div>
          )}
          {r.story && (
            <div className="meta-card">
              <div className="meta-label">📖 Hook</div>
              <p style={{ fontStyle: 'italic' }}>"{r.story.hook}"</p>
            </div>
          )}
          <div className="meta-card">
            <div className="meta-label">🎙️ Voiceover</div>
            <audio controls style={{ width: '100%', marginTop: '0.25rem', accentColor: '#7c3aed' }}>
              <source src={assetUrl(f.voiceover)} type="audio/mpeg" />
            </audio>
          </div>
        </div>
      </div>

      {/* Before / After */}
      {r.staged_image_url && (
        <>
          <div className="section-heading">Before &amp; After</div>
          <div className="before-after">
            <div className="img-card">
              <img
                src={assetUrl(r.image_path)}
                alt="Original room"
              />
              <span className="img-card-label">Original</span>
            </div>
            <div className="img-card">
              <img src={assetUrl(f.staged_room)} alt="AI-staged room" />
              <span className="img-card-label">AI Staged ✨</span>
            </div>
          </div>
        </>
      )}

      {/* Agent outputs */}
      <div className="section-heading">Agent Reasoning Trail</div>
      <div className="agent-grid">
        {r.room_description && (
          <div className="agent-card">
            <div className="agent-title"><span className="ic">🔍</span> Room Analysis</div>
            <p style={{ fontWeight: 600, marginBottom: '0.3rem' }}>
              {r.room_description.room_type} · {r.room_description.size}
            </p>
            <p style={{ marginBottom: '0.5rem' }}>{r.room_description.lighting}</p>
            <div className="tag-row">
              {r.room_description.style_cues.map(s => <span key={s} className="tag">{s}</span>)}
            </div>
          </div>
        )}
        {r.persona && (
          <div className="agent-card">
            <div className="agent-title"><span className="ic">👤</span> Persona</div>
            <p>{r.persona.persona}</p>
            {r.persona.reasoning && (
              <p style={{ marginTop: '0.4rem', fontSize: '0.78rem', color: 'var(--muted)', fontStyle: 'italic' }}>
                {r.persona.reasoning}
              </p>
            )}
          </div>
        )}
        {r.design && (
          <div className="agent-card">
            <div className="agent-title"><span className="ic">🎨</span> Design</div>
            <p style={{ fontWeight: 600, marginBottom: '0.4rem' }}>{r.design.style}</p>
            <ul>
              {r.design.furniture_needed.slice(0, 5).map(i => <li key={i}>{i}</li>)}
            </ul>
          </div>
        )}
        {r.story && (
          <div className="agent-card">
            <div className="agent-title"><span className="ic">📖</span> Story Arc</div>
            <p style={{ fontWeight: 500, marginBottom: '0.35rem' }}>{r.story.character}</p>
            <p style={{ fontSize: '0.78rem', color: 'var(--muted)' }}>{r.story.emotional_arc}</p>
          </div>
        )}
      </div>

      {/* Storyboard */}
      {r.story?.beats && (
        <>
          <div className="section-heading">Storyboard</div>
          <div className="storyboard">
            <div className="storyboard-header">
              <span style={{ fontSize: '0.75rem', fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.5px', color: 'var(--muted)' }}>
                {r.story.beats.length} beats
              </span>
              <span style={{ marginLeft: 'auto' }} className="hook">"{r.story.hook}"</span>
            </div>
            <div className="beat-row">
              {r.story.beats.map(b => (
                <div key={b.beat} className="beat-cell">
                  <div className="beat-num-badge">{b.beat}</div>
                  <div className="desc">{b.description}</div>
                  <div className="narr">"{b.narration}"</div>
                </div>
              ))}
            </div>
          </div>
        </>
      )}

      {/* Publisher */}
      {r.publisher && (
        <>
          <div className="section-heading">Social Post</div>
          <div className="social-card">
            <p className="social-caption">{r.publisher.caption}</p>
            <div className="tag-row" style={{ marginBottom: '0.75rem' }}>
              {r.publisher.hashtags.map(h => (
                <span key={h} className="tag">#{h.replace(/^#/, '')}</span>
              ))}
            </div>
            <span className="social-cta">📣 {r.publisher.cta}</span>
          </div>
        </>
      )}

      {/* Downloads */}
      <div className="section-heading">Downloads</div>
      <div className="downloads-grid">
        <a className="dl-btn" href={assetUrl(f.final_reel)} download>⬇ Final Reel</a>
        <a className="dl-btn" href={assetUrl(f.staged_room)} download>⬇ Staged Image</a>
        <a className="dl-btn" href={assetUrl(f.voiceover)} download>⬇ Voiceover</a>
        <a className="dl-btn" href={assetUrl(f.subtitles)} download>⬇ Subtitles</a>
        <a className="dl-btn" href={f.output_json} download>⬇ Pipeline JSON</a>
      </div>

      <div className="reset-row">
        <button className="btn-ghost" onClick={onReset}>← Run another room</button>
      </div>
    </div>
  )
}

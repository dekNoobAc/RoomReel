import type { JobResponse } from './types'

// Vite proxy forwards /api → http://localhost:3000
// so no base URL needed — works in dev and when served from same origin

export async function runPipelineUpload(file: File): Promise<string> {
  const form = new FormData()
  form.append('image', file)
  const res = await fetch('/api/run', { method: 'POST', body: form })
  if (!res.ok) {
    const text = await res.text()
    throw new Error(`Upload failed (${res.status}): ${text}`)
  }
  const data = await res.json()
  return data.job_id as string
}

export async function runPipelineUrl(imageUrl: string): Promise<string> {
  const res = await fetch('/api/run/url', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ image_url: imageUrl }),
  })
  if (!res.ok) {
    const text = await res.text()
    throw new Error(`URL run failed (${res.status}): ${text}`)
  }
  const data = await res.json()
  return data.job_id as string
}

export async function getJob(jobId: string): Promise<JobResponse> {
  const res = await fetch(`/api/jobs/${jobId}`)
  if (!res.ok) throw new Error(`Job not found: ${res.status}`)
  return res.json()
}

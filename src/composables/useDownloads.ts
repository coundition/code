import { computed, ref, watch } from 'vue'
import { backend, onDownload } from '../lib/backend'
import type { Download, DownloadUpdate, Work } from '../types/game'
import { useLibrary } from './useLibrary'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'

interface Job {
  folder: string
  shortcut?: boolean
  size: number
  done: number
  work?: Work
}

export interface Sample {
  network: number
  disk: number
}

export const SAMPLES = 120

const saved: Record<string, Job> = JSON.parse(localStorage.getItem('downloads') ?? '{}')
const jobs = ref(saved)
const downloads = ref<Record<string, Download>>(
  Object.fromEntries(Object.keys(saved).map((id) => [id, { state: 'paused' as const }])),
)
const finished = ref<string[]>([])
const samples = ref<Sample[]>([])
type Leaving = 'Pausing' | 'Stopping' | 'Deleting'

const leaving = ref<Record<string, Leaving>>({})
const waiting = ref<string[]>([])
let measured = ''

const { say, fail } = useNotice()
const library = useLibrary()
const { online, check, checkSometimes } = useNetwork()

watch(jobs, (value) => localStorage.setItem('downloads', JSON.stringify(value)), { deep: true })

const kindOf = (id: string) => jobs.value[id]?.work?.kind ?? 'install'

const activeId = computed(() =>
  Object.keys(downloads.value).find((id) => ['preparing', 'checking', 'downloading'].includes(downloads.value[id].state)),
)

function percentOf(id: string) {
  const download = downloads.value[id]
  if (download?.state === 'checking') return download.percent
  const job = jobs.value[id]
  return job?.size ? Math.min(100, (job.done / job.size) * 100) : 0
}

function measure(id: string, update: Extract<Download, { state: 'downloading' }>) {
  const job = jobs.value[id]
  if (job && update.total) {
    job.size = Math.max(job.size, update.total)
    job.done = job.size - update.total + (update.total * update.percent) / 100
  }
  const before = measured === id ? samples.value : []
  samples.value = [...before, { network: update.bytes_per_second, disk: update.disk_per_second }].slice(-SAMPLES)
  measured = id
  if (!update.bytes_per_second) checkSometimes()
}

function waitForNetwork() {
  const active = activeId.value
  const queued = Object.keys(downloads.value).filter((id) => downloads.value[id].state === 'queued')
  const stopped = [...(active ? [active] : []), ...queued].filter((id) => !leaving.value[id])
  waiting.value.push(...stopped.filter((id) => !waiting.value.includes(id)))
  for (const id of [...stopped].reverse()) pause(id)
}

async function goOn() {
  for (const id of [...waiting.value]) {
    if (!online.value) return
    if (leaving.value[id] || downloads.value[id]?.state !== 'paused') continue
    waiting.value = waiting.value.filter((other) => other !== id)
    await resume(id)
  }
}

watch(online, (value) => (value ? goOn() : waitForNetwork()))

function forget(id: string) {
  waiting.value = waiting.value.filter((other) => other !== id)
  delete leaving.value[id]
  delete downloads.value[id]
  delete jobs.value[id]
}

async function explain(id: string, text: string) {
  if (await check()) fail(text)
  else if (!waiting.value.includes(id)) waiting.value.push(id)
}

async function onUpdate(update: DownloadUpdate) {
  const { id, state } = update
  if (state === 'queued' || state === 'preparing' || state === 'checking' || state === 'downloading') {
    downloads.value[id] = update
    if (state === 'downloading') measure(id, update)
    return
  }
  const how = leaving.value[id]
  delete leaving.value[id]
  const title = library.find(id)?.title ?? 'The game'
  const kind = kindOf(id)
  if (state === 'done') {
    if (jobs.value[id]?.shortcut) await backend.setShortcut(id, true).catch(fail)
    await library.reload()
    forget(id)
    finished.value = [id, ...finished.value.filter((other) => other !== id)]
    say(kind === 'repair' ? `The files of ${title} are complete` : `${title} is ready to play`)
    return
  }
  if (state === 'failed' || how === 'Pausing') {
    downloads.value[id] = { state: 'paused' }
    if (state === 'failed') await explain(id, `${title}: ${update.error}`)
    await goOn()
    return
  }
  forget(id)
  if (kind !== 'install') say(kind === 'repair' ? `Stopped repairing ${title}` : `Stopped changing the DLC of ${title}`)
  else say(how === 'Deleting' ? `Deleted the files of ${title}` : `Stopped downloading ${title}. Install it again to pick up where you left off.`)
}

async function start() {
  const stop = await onDownload(onUpdate)
  for (const update of await backend.activeDownloads()) {
    if (downloads.value[update.id]?.state !== 'downloading') await onUpdate(update)
  }
  return stop
}

async function install(id: string, folder: string, shortcut = false, work: Work = { kind: 'install' }) {
  const before = jobs.value[id]
  jobs.value[id] = { folder, shortcut, size: before?.size ?? 0, done: before?.done ?? 0, work }
  try {
    await backend.install(id, folder, work)
  } catch (error) {
    if (!downloads.value[id]) delete jobs.value[id]
    fail(error)
  }
}

const resume = (id: string) => install(id, jobs.value[id].folder, jobs.value[id].shortcut, jobs.value[id].work)

function leave(id: string, how: Leaving) {
  leaving.value[id] = how
  backend.cancelInstall(id, how === 'Deleting').catch((error) => {
    delete leaving.value[id]
    fail(error)
  })
}

const pause = (id: string) => leave(id, 'Pausing')
const discard = (id: string) => leave(id, 'Deleting')

function cancel(id: string) {
  if (downloads.value[id]?.state === 'paused') forget(id)
  else leave(id, 'Stopping')
}

export const useDownloads = () => ({
  downloads,
  leaving,
  waiting,
  finished,
  samples,
  activeId,
  percentOf,
  kindOf,
  jobs,
  start,
  install,
  pause,
  resume,
  cancel,
  discard,
})

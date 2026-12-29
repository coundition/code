import { computed, ref, watch } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { backend, onUpdateProgress } from '../lib/backend'
import type { Offer, UpdateKind, UpdateProgress } from '../types/game'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'

const EVERY = 10 * 60_000

const version = ref('')
const kind = ref<UpdateKind | null>('package')
const phase = ref<'idle' | 'checking' | 'downloading' | 'failed' | 'ready' | 'installing'>('idle')
const offer = ref<Offer | null>(null)
const progress = ref<UpdateProgress>({ received: 0, total: null })
const checked = ref<Date | null>(null)
const problem = ref('')
const open = ref(false)

const { online } = useNetwork()
const { sessions } = useSessions()
const { fail } = useNotice()

const playing = computed(() => Object.keys(sessions.value))
const percent = computed(() => (progress.value.total ? Math.min(100, (progress.value.received / progress.value.total) * 100) : 0))

async function download() {
  phase.value = 'downloading'
  progress.value = { received: 0, total: null }
  try {
    await backend.downloadUpdate()
    phase.value = 'ready'
  } catch {
    phase.value = 'failed'
  }
}

async function check(asked = false) {
  if (!kind.value || phase.value !== 'idle') return
  phase.value = 'checking'
  try {
    offer.value = await backend.checkUpdate()
    checked.value = new Date()
  } catch {
    phase.value = 'idle'
    if (asked) fail("Couldn't check for updates. Try again in a few minutes.")
    return
  }
  phase.value = 'idle'
  if (!offer.value) return
  open.value = true
  await download()
}

async function install() {
  phase.value = 'installing'
  problem.value = ''
  try {
    if (await backend.installUpdate()) return
  } catch (error) {
    problem.value = String(error)
  }
  phase.value = 'ready'
}

function look() {
  if (!online.value || playing.value.length) return
  if (phase.value === 'failed' && !open.value) download()
  else check()
}

async function updateAtStart() {
  await check()
  if (phase.value === 'ready' && open.value && !playing.value.length && kind.value !== 'development') await install()
}

async function start() {
  ;[version.value, kind.value] = await Promise.all([getVersion(), backend.updateKind()])
  const stopProgress = await onUpdateProgress((update) => (progress.value = update))
  const timer = setInterval(look, EVERY)
  const stopWatching = watch(() => online.value && !playing.value.length, look)
  if (online.value && !playing.value.length) updateAtStart()
  return () => {
    stopProgress()
    stopWatching()
    clearInterval(timer)
  }
}

export const useUpdater = () => ({ version, kind, phase, offer, progress, percent, checked, problem, open, playing, start, check, download, install })

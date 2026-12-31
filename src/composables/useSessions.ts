import { ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { backend, onSession } from '../lib/backend'
import type { Session, SessionUpdate } from '../types/game'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { useSettings } from './useSettings'

const sessions = ref<Record<string, Session>>({})
let minimized = false

export const isBusy = (session?: Session) => session === 'starting' || session === 'syncing'

const { fail } = useNotice()
const { settings } = useSettings()
const library = useLibrary()

function onUpdate(update: SessionUpdate) {
  if (update.state !== 'stopped') {
    sessions.value[update.id] = update.state
    if (update.state === 'running' && settings.value?.minimize_while_playing) {
      minimized = true
      getCurrentWindow().minimize().catch(fail)
    }
    return
  }
  delete sessions.value[update.id]
  if (minimized && !Object.keys(sessions.value).length) {
    minimized = false
    getCurrentWindow().unminimize().catch(fail)
  }
  library.reload()
  if (update.error) fail(`${library.find(update.id)?.title ?? 'The game'}: ${update.error}`)
}

async function start() {
  const stop = await onSession(onUpdate)
  for (const update of await backend.activeGames()) {
    if (update.state !== 'stopped') sessions.value[update.id] = update.state
  }
  return stop
}

const play = (id: string) => backend.play(id).catch(fail)
const stop = (id: string) => backend.stop(id).catch(fail)

export const useSessions = () => ({ sessions, start, play, stop })

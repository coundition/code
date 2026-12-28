import { computed, watch } from 'vue'
import { backend, onTray } from '../lib/backend'
import type { TrayGame } from '../types/game'
import { useAccounts } from './useAccounts'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'
import { useSettings } from './useSettings'
import { useView, type Place } from './useView'

const GAMES = 5

const { connected } = useAccounts()
const { installed, find } = useLibrary()
const { sessions, stop } = useSessions()
const { downloads } = useDownloads()
const { removing } = useGameActions()
const { place, activate } = useView()
const { open: settingsOpen } = useSettings()
const { fail } = useNotice()

const games = computed<TrayGame[] | null>(() => {
  if (!connected.value.length) return null
  const running = (id: string) => Number(id in sessions.value)
  return [...installed.value]
    .sort((a, b) => running(b.id) - running(a.id) || (b.played?.last ?? 0) - (a.played?.last ?? 0) || a.title.localeCompare(b.title))
    .slice(0, GAMES)
    .map(({ id, title }) => {
      const session = sessions.value[id]
      return {
        id,
        label: session && session !== 'starting' ? `Stop ${title}` : title,
        enabled: session !== 'starting' && !downloads.value[id] && !removing.value.includes(id),
      }
    })
})

function choose(item: string) {
  const [kind, id] = item.split(':')
  if (kind === 'page') {
    if (id === 'settings') settingsOpen.value = true
    else place.value = id as Place
    return
  }
  const game = find(id)
  if (!game) return
  if (sessions.value[id]) stop(id)
  else activate(game)
}

function start() {
  watch(() => JSON.stringify(games.value), () => backend.setTrayGames(games.value).catch(fail), { immediate: true })
  return onTray(choose)
}

export const useTray = () => ({ start })

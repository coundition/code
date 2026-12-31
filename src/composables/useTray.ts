import { computed, watch } from 'vue'
import { backend, onTray } from '../lib/backend'
import type { Game, TrayGame } from '../types/game'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useFaces } from './useFaces'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { usePersonal } from './usePersonal'
import { isBusy, useSessions } from './useSessions'
import { useSettings } from './useSettings'
import { statusOf } from './useStatus'
import { useSetup } from './useSetup'
import type { Place } from './usePlace'
import { useView } from './useView'

const GAMES = 5

const { running: settingUp } = useSetup()
const { installed, find } = useLibrary()
const { sessions, stop } = useSessions()
const { downloads, activeId, percentOf } = useDownloads()
const { removing } = useGameActions()
const { place, activate } = useView()
const { open: settingsOpen } = useSettings()
const { fail } = useNotice()
const { isFavourite, isHidden } = usePersonal()
const { isFace, playedOf, mustAsk } = useFaces()

const games = computed<TrayGame[] | null>(() => {
  if (settingUp.value) return null
  const running = (id: string) => Number(id in sessions.value)
  const favourite = (game: Game) => Number(isFavourite(game))
  return installed.value
    .filter((game) => isFace(game) && !isHidden(game))
    .sort((a, b) => running(b.id) - running(a.id) || favourite(b) - favourite(a) || (playedOf(b, true)?.last ?? 0) - (playedOf(a, true)?.last ?? 0) || a.title.localeCompare(b.title))
    .slice(0, GAMES)
    .map(({ id, title }) => {
      const session = sessions.value[id]
      return {
        id,
        label: session && !isBusy(session) ? `Stop ${title}` : title,
        enabled: !isBusy(session) && !downloads.value[id] && !removing.value.includes(id),
      }
    })
})

const current = computed(() => {
  const game = find(activeId.value ?? Object.keys(downloads.value)[0] ?? '')
  if (!game) return ''
  const downloading = downloads.value[game.id].state === 'downloading'
  return `${game.title}, ${downloading ? `${Math.floor(percentOf(game.id))}%` : statusOf(game)}`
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
  if (sessions.value[id]) return isBusy(sessions.value[id]) ? undefined : stop(id)
  if (mustAsk(game)) backend.showWindow().catch(fail)
  activate(game, true)
}

function start() {
  watch(current, (value) => backend.setTrayDownload(value).catch(fail), { immediate: true })
  watch(() => JSON.stringify(games.value), () => backend.setTrayGames(games.value).catch(fail), { immediate: true })
  return onTray(choose)
}

export const useTray = () => ({ start })

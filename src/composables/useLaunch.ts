import { getCurrentWindow } from '@tauri-apps/api/window'
import { backend, onPlay } from '../lib/backend'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'
import { useView } from './useView'

const { sessions, play } = useSessions()
const { downloads } = useDownloads()
const { removing } = useGameActions()
const { find, reload } = useLibrary()
const { showGame } = useView()
const { fail } = useNotice()

async function launch() {
  const id = await backend.wantedGame()
  if (!id || sessions.value[id]) return
  if (!downloads.value[id] && !removing.value.includes(id)) return play(id)
  await getCurrentWindow().show()
  const game = find(id)
  if (game) showGame(game)
  fail(`${game?.title ?? 'The game'} can't start while it is being downloaded or removed.`)
}

async function start() {
  await reload()
  const stop = await onPlay(() => launch().catch(fail))
  await launch()
  return stop
}

export const useLaunch = () => ({ start })

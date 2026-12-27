import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { hasUpdate } from './useLibrary'
import { useSessions } from './useSessions'

const { downloads, leaving, percentOf } = useDownloads()
const { sessions } = useSessions()

export function statusOf(game: Game): string {
  const session = sessions.value[game.id]
  const download = downloads.value[game.id]
  if (session) return session === 'running' ? 'Running' : 'Starting'
  if (leaving.value[game.id]) return leaving.value[game.id]
  if (download?.state === 'downloading') return `Downloading ${Math.floor(percentOf(game.id))}%`
  if (download?.state === 'paused') return 'Paused'
  if (download) return download.state === 'queued' ? 'Waiting' : 'Getting ready'
  if (hasUpdate(game)) return 'Update available'
  if (game.installed) return 'Installed'
  return game.needs_launcher ? `Needs ${launcherOf(game)}` : 'Not installed'
}

export function waitingFor(game: Game): string | null {
  const state = downloads.value[game.id]?.state
  return leaving.value[game.id] || state === 'queued' || state === 'preparing' ? statusOf(game) : null
}

export const launcherOf = (game: Game) => game.needs_launcher?.replace(/^The /, 'the ')

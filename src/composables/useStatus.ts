import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { hasUpdate, isOnDisk } from './useLibrary'
import { useSessions } from './useSessions'

const { downloads, leaving, waiting, percentOf, kindOf } = useDownloads()
const { sessions } = useSessions()

function doing(game: Game) {
  const kind = kindOf(game.id)
  if (kind === 'repair') return 'Repairing'
  if (kind === 'dlc') return 'Downloading DLC'
  return game.installed ? 'Updating' : 'Downloading'
}

export function statusOf(game: Game): string {
  const session = sessions.value[game.id]
  const download = downloads.value[game.id]
  if (session) return session === 'running' ? 'Running' : session === 'syncing' ? 'Checking saves' : 'Starting'
  if (leaving.value[game.id]) return leaving.value[game.id]
  if (download?.state === 'downloading') return `${doing(game)} ${Math.floor(percentOf(game.id))}%`
  if (download?.state === 'checking') return `Checking files ${Math.floor(download.percent)}%`
  if (waiting.value.includes(game.id)) return 'Waiting for internet'
  if (download?.state === 'paused') return 'Paused'
  if (download) return download.state === 'queued' ? 'Waiting' : 'Getting ready'
  if (hasUpdate(game)) return 'Update available'
  if (game.installed) return 'Installed'
  if (game.linux === 'blocked' || game.linux === 'unsupported') return 'Not supported'
  if (isOnDisk(game)) return 'On disk'
  return game.needs_launcher ? `Needs ${launcherOf(game)}` : 'Not installed'
}

export function waitingFor(game: Game): string | null {
  const state = downloads.value[game.id]?.state
  return leaving.value[game.id] || waiting.value.includes(game.id) || state === 'queued' || state === 'preparing' ? statusOf(game) : null
}

export const launcherOf = (game: Game) => game.needs_launcher?.replace(/^The /, 'the ')

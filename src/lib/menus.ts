import { ArrowDownToLine, BookmarkMinus, BookmarkPlus, CircleArrowUp, Download, FileText, FolderCog, FolderOpen, LayoutGrid, Pause, Play, Square, Trash2, X } from '@lucide/vue'
import { useDownloads } from '../composables/useDownloads'
import { useGameActions } from '../composables/useGameActions'
import { hasUpdate } from '../composables/useLibrary'
import { under, useMenu, type MenuEntry } from '../composables/useMenu'
import { useNetwork } from '../composables/useNetwork'
import { useSessions } from '../composables/useSessions'
import { launcherOf, waitingFor } from '../composables/useStatus'
import { useView } from '../composables/useView'
import type { Game } from '../types/game'

const view = useView()
const actions = useGameActions()
const { online } = useNetwork()
const { sessions, stop } = useSessions()
const { downloads, leaving, pause, resume, cancel } = useDownloads()

function mainEntries(game: Game): MenuEntry[] {
  const session = sessions.value[game.id]
  if (session === 'starting') return [{ label: 'Starting', icon: Play, run: () => {}, disabled: true }]
  if (session) return [{ label: 'Stop', icon: Square, run: () => stop(game.id) }]
  const download = downloads.value[game.id]
  if (download) {
    const paused = download.state === 'paused'
    return [
      {
        label: waitingFor(game) ?? (paused ? 'Resume' : 'Pause'),
        icon: paused ? Play : Pause,
        run: () => (paused ? resume(game.id) : pause(game.id)),
        disabled: !!waitingFor(game) || (paused && !online.value),
      },
      { label: 'Stop download', icon: X, run: () => cancel(game.id), disabled: !!leaving.value[game.id] },
    ]
  }
  const keys = view.isList.value ? 'Enter' : undefined
  if (!game.installed) {
    if (game.linux === 'blocked') return [{ label: 'Blocked by its anti-cheat', icon: Download, run: () => {}, disabled: true }]
    if (game.needs_launcher) return [{ label: `Needs ${launcherOf(game)}`, icon: Download, run: () => {}, disabled: true }]
    return [{ label: 'Install', icon: Download, run: () => view.activate(game), keys, disabled: !online.value }]
  }
  if (actions.removing.value.includes(game.id)) return [{ label: 'Uninstalling', icon: Trash2, run: () => {}, disabled: true }]
  const entries: MenuEntry[] = [{ label: 'Play', icon: Play, run: () => view.activate(game), keys }]
  if (hasUpdate(game)) entries.push({ label: 'Update', icon: CircleArrowUp, run: () => actions.update(game), disabled: !online.value })
  return entries
}

function placeEntries(game: Game): MenuEntry[] {
  if (view.place.value === 'downloads') return [{ label: 'Show in library', icon: LayoutGrid, run: () => view.showGame(game) }]
  if (!downloads.value[game.id]) return []
  return [{ label: 'Show in Downloads', icon: ArrowDownToLine, run: () => (view.place.value = 'downloads') }]
}

function gameEntries(game: Game): MenuEntry[] {
  const first = [...mainEntries(game), ...placeEntries(game)]
  if (!game.installed) return first
  const { shortcut } = game.installed
  const removing = actions.removing.value.includes(game.id)
  const busy = removing || !!sessions.value[game.id] || !!downloads.value[game.id]
  return [
    ...first,
    'line',
    { label: 'Open game folder', icon: FolderOpen, run: () => actions.openFolder(game) },
    { label: shortcut ? 'Remove shortcut' : 'Add shortcut', icon: shortcut ? BookmarkMinus : BookmarkPlus, run: () => actions.setShortcut(game, !shortcut), disabled: removing },
    'line',
    { label: 'Open Proton folder', icon: FolderCog, run: () => actions.openPrefix(game) },
    { label: 'Open log', icon: FileText, run: () => actions.openLog(game) },
    'line',
    { label: 'Uninstall', icon: Trash2, run: () => (view.dialog.value = 'uninstall'), disabled: busy, danger: true },
  ]
}

export function openGameMenu(game: Game, event: MouseEvent) {
  view.select(game)
  const [x, y] = event.type === 'click' ? under(event) : [event.clientX, event.clientY]
  useMenu().show(gameEntries(game), x, y)
}

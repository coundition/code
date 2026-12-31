import { ArrowDownToLine, BookmarkMinus, BookmarkPlus, CircleArrowUp, Download, FileText, FolderCog, FolderOpen, LayoutGrid, Pause, Play, Puzzle, SlidersHorizontal, Square, Trash2, Wrench, X } from '@lucide/vue'
import { useDlc } from '../composables/useDlc'
import { useDownloads } from '../composables/useDownloads'
import { useGameActions } from '../composables/useGameActions'
import { hasUpdate } from '../composables/useLibrary'
import { under, useMenu, type MenuEntry } from '../composables/useMenu'
import { useNetwork } from '../composables/useNetwork'
import { isBusy, useSessions } from '../composables/useSessions'
import { launcherOf, statusOf, waitingFor } from '../composables/useStatus'
import { useStopDownload } from '../composables/useStopDownload'
import { useView } from '../composables/useView'
import type { Game } from '../types/game'
import RockstarIcon from '../components/ui/RockstarIcon.vue'
import { personalEntries } from './personalMenus'

const view = useView()
const actions = useGameActions()
const isRockstar = (game: Game) => game.store === 'epic' && !!game.developer?.toLowerCase().startsWith('rockstar')
const { online } = useNetwork()
const { sessions, stop } = useSessions()
const { downloads, leaving, pause, resume } = useDownloads()
const { dlcOf } = useDlc()
const { askStop } = useStopDownload()

function mainEntries(game: Game): MenuEntry[] {
  const session = sessions.value[game.id]
  if (isBusy(session)) return [{ label: statusOf(game), icon: Play, run: () => {}, disabled: true }]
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
      { label: 'Stop download', icon: X, run: () => askStop(game), disabled: !!leaving.value[game.id] },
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
  const first: MenuEntry[] = [...mainEntries(game), ...placeEntries(game), 'line', ...personalEntries(game)]
  const last: MenuEntry[] = ['line', { label: 'Game settings', icon: SlidersHorizontal, run: () => (view.dialog.value = 'settings') }]
  if (!game.installed) return [...first, ...last]
  const { shortcut } = game.installed
  const removing = actions.removing.value.includes(game.id)
  const busy = removing || !!sessions.value[game.id] || !!downloads.value[game.id]
  return [
    ...first,
    'line',
    ...(dlcOf(game).length ? [{ label: 'DLC', icon: Puzzle, run: () => (view.dialog.value = 'dlc') }] : []),
    { label: 'Open game folder', icon: FolderOpen, run: () => actions.openFolder(game) },
    { label: shortcut ? 'Remove shortcut' : 'Add shortcut', icon: shortcut ? BookmarkMinus : BookmarkPlus, run: () => actions.setShortcut(game, !shortcut), disabled: removing },
    'line',
    ...(isRockstar(game) ? [{ label: 'Rockstar Games Launcher', icon: RockstarIcon, run: () => (view.dialog.value = 'rockstar'), disabled: busy }] : []),
    { label: 'Open Proton folder', icon: FolderCog, run: () => actions.openPrefix(game) },
    { label: 'Open log', icon: FileText, run: () => actions.openLog(game) },
    { label: 'Repair files', icon: Wrench, run: () => actions.repair(game), disabled: busy || !online.value },
    'line',
    { label: 'Uninstall', icon: Trash2, run: () => (view.dialog.value = 'uninstall'), disabled: busy, danger: true },
    ...last,
  ]
}

export function openGameMenu(game: Game, event: MouseEvent) {
  view.select(game)
  const [x, y] = event.type === 'click' ? under(event) : [event.clientX, event.clientY]
  useMenu().show(gameEntries(game), x, y)
}

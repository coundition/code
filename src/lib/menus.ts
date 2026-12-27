import { nextTick } from 'vue'
import { ArrowDownToLine, BookmarkMinus, BookmarkPlus, CircleArrowUp, Download, FileText, FolderCog, FolderOpen, FunnelX, LayoutGrid, List, Pause, Play, RefreshCw, Search, Square, Trash2, X } from '@lucide/vue'
import { useAccounts } from '../composables/useAccounts'
import { useDownloads } from '../composables/useDownloads'
import { useGameActions } from '../composables/useGameActions'
import { hasUpdate } from '../composables/useLibrary'
import { useMenu, type MenuEntry } from '../composables/useMenu'
import { useNetwork } from '../composables/useNetwork'
import { useQuit } from '../composables/useQuit'
import { useSessions } from '../composables/useSessions'
import { launcherOf, waitingFor } from '../composables/useStatus'
import { useView, type CoverSize, type Filter, type Sort } from '../composables/useView'
import type { Game } from '../types/game'

const view = useView()
const actions = useGameActions()
const { connected } = useAccounts()
const { online } = useNetwork()
const { sessions, stop } = useSessions()
const { downloads, leaving, pause, resume, cancel } = useDownloads()

const MENU_WIDTH = 220

async function focusSearch() {
  if (!view.isList.value) view.place.value = 'all'
  await nextTick()
  document.querySelector<HTMLInputElement>('#search')?.select()
}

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

export function openListMenu(event: MouseEvent) {
  const { layout, filters } = view
  const entries: MenuEntry[] = [
    { label: 'Refresh', icon: RefreshCw, run: view.refreshList, keys: 'Ctrl+R', disabled: !online.value || view.listRefreshing.value },
    { label: 'Search games', icon: Search, run: focusSearch, keys: 'Ctrl+F' },
    'line',
    { label: 'Covers', icon: LayoutGrid, checked: layout.value === 'covers', run: () => (layout.value = 'covers') },
    { label: 'List', icon: List, checked: layout.value === 'table', run: () => (layout.value = 'table') },
  ]
  if (filters.value.length) entries.push('line', { label: 'Clear filters', icon: FunnelX, run: view.clearFilters })
  useMenu().show(entries, event.clientX, event.clientY)
}

export const sortNames: Record<Sort, string> = { name: 'Name', played: 'Last played', size: 'Size on disk' }

export function openChoiceMenu<T>(event: MouseEvent, choices: { value: T; label: string }[], current: T, choose: (value: T) => void) {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const entries = choices.map(({ value, label }) => ({ label, checked: value === current, run: () => choose(value) }))
  useMenu().show(entries, box.right - MENU_WIDTH, box.bottom + 6)
}

export const directionNames: Record<Sort, [string, string]> = {
  name: ['A to Z', 'Z to A'],
  played: ['Newest first', 'Oldest first'],
  size: ['Largest first', 'Smallest first'],
}

const coverNames: Record<CoverSize, string> = { small: 'Small', medium: 'Medium', large: 'Large' }

export function openSortMenu(event: MouseEvent) {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const { sort, reversed } = view
  const show = () => useMenu().show(entries(), box.right - MENU_WIDTH, box.bottom + 6)
  const pick = (value: Sort, back: boolean) => {
    sort.value = value
    reversed.value = back
    show()
  }
  const entries = (): MenuEntry[] => [
    ...(Object.keys(sortNames) as Sort[]).map((value) => ({
      label: sortNames[value],
      checked: value === sort.value,
      stay: true,
      run: () => pick(value, value === sort.value && reversed.value),
    })),
    'line',
    ...directionNames[sort.value].map((label, index) => ({
      label,
      checked: reversed.value === !!index,
      stay: true,
      run: () => pick(sort.value, !!index),
    })),
  ]
  show()
}

export function openCoverMenu(event: MouseEvent) {
  const choices = (Object.keys(coverNames) as CoverSize[]).map((value) => ({ value, label: coverNames[value] }))
  openChoiceMenu(event, choices, view.coverSize.value, (value) => (view.coverSize.value = value))
}

export function openFilterMenu(event: MouseEvent) {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const { filters, place } = view
  const show = () => useMenu().show(entries(), box.right - MENU_WIDTH, box.bottom + 6)
  const entry = (value: Filter, label: string): MenuEntry => ({
    label,
    checked: filters.value.includes(value),
    stay: true,
    run: () => {
      view.toggleFilter(value)
      show()
    },
  })
  const entries = (): MenuEntry[] => {
    const onlyInstalled = place.value === 'installed' || place.value === 'updates'
    return [
      ...(onlyInstalled ? [] : [entry('installed', 'Installed'), entry('missing', 'Not installed')]),
      entry('unplayed', 'Not played yet'),
      'line',
      { label: 'Clear filters', disabled: !filters.value.length, run: view.clearFilters },
    ]
  }
  show()
}

export function openGameMenu(game: Game, event: MouseEvent) {
  view.select(game)
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const [x, y] = event.type === 'click' ? [box.right - MENU_WIDTH, box.bottom + 6] : [event.clientX, event.clientY]
  useMenu().show(gameEntries(game), x, y)
}

export const shortcuts: { key: string; label: string; run: () => void }[] = [
  { key: '1', label: 'All games', run: () => (view.place.value = 'all') },
  { key: '2', label: 'Installed games', run: () => (view.place.value = 'installed') },
  { key: '3', label: 'Downloads', run: () => (view.place.value = 'downloads') },
  { key: '4', label: 'Connectors', run: () => (view.place.value = 'connectors') },
  { key: ',', label: 'Settings', run: () => (view.place.value = 'settings') },
  { key: 'f', label: 'Search games', run: focusSearch },
  { key: 'r', label: 'Refresh the library', run: view.refreshList },
  { key: 'q', label: 'Quit Coundition', run: () => useQuit().quit() },
]

export function onShortcut(event: KeyboardEvent) {
  const run = event.ctrlKey && !event.altKey && !event.shiftKey ? shortcuts.find((shortcut) => shortcut.key === event.key.toLowerCase())?.run : undefined
  if (!run || (!connected.value.length && event.key !== 'q')) return
  event.preventDefault()
  run()
}

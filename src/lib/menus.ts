import { nextTick } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useAccounts } from '../composables/useAccounts'
import { useDownloads } from '../composables/useDownloads'
import { useGameActions } from '../composables/useGameActions'
import { hasUpdate, useLibrary } from '../composables/useLibrary'
import { useMenu, type MenuEntry } from '../composables/useMenu'
import { useNetwork } from '../composables/useNetwork'
import { useSessions } from '../composables/useSessions'
import { waitingFor } from '../composables/useStatus'
import { useView, type CoverSize, type Filter, type Sort } from '../composables/useView'
import type { Game } from '../types/game'
import { storeNames } from './stores'

const view = useView()
const actions = useGameActions()
const { connected } = useAccounts()
const { refresh } = useLibrary()
const { online } = useNetwork()
const { sessions, stop } = useSessions()
const { downloads, leaving, pause, resume, cancel } = useDownloads()

const MENU_WIDTH = 220

async function focusSearch() {
  if (!view.isList.value) view.place.value = 'all'
  await nextTick()
  document.querySelector<HTMLInputElement>('#search')?.select()
}

const quit = () => getCurrentWindow().close()

function mainEntries(game: Game): MenuEntry[] {
  const session = sessions.value[game.id]
  if (session) return [{ label: 'Stop', run: () => stop(game.id), disabled: session === 'starting' }]
  const download = downloads.value[game.id]
  if (download) {
    const paused = download.state === 'paused'
    return [
      {
        label: waitingFor(game) ?? (paused ? 'Resume' : 'Pause'),
        run: () => (paused ? resume(game.id) : pause(game.id)),
        disabled: !!waitingFor(game) || (paused && !online.value),
      },
      { label: 'Stop download', run: () => cancel(game.id), disabled: !!leaving.value[game.id] },
    ]
  }
  if (!game.installed) return [{ label: 'Install', run: () => view.activate(game), keys: 'Enter', disabled: !!game.needs_launcher || !online.value }]
  const removing = actions.removing.value === game.id
  const entries: MenuEntry[] = [{ label: 'Play', run: () => view.activate(game), keys: 'Enter', disabled: removing }]
  if (hasUpdate(game)) entries.push({ label: 'Update', run: () => actions.update(game), disabled: removing || !online.value })
  return entries
}

function gameEntries(game: Game): MenuEntry[] {
  if (!game.installed) return mainEntries(game)
  const busy = !!sessions.value[game.id] || !!downloads.value[game.id] || actions.removing.value === game.id
  return [
    ...mainEntries(game),
    'line',
    { label: 'Open game folder', run: () => actions.openFolder(game) },
    { label: 'Open Proton folder', run: () => actions.openPrefix(game) },
    { label: 'Open log', run: () => actions.openLog(game) },
    'line',
    { label: 'Uninstall', run: () => (view.dialog.value = 'uninstall'), disabled: busy, danger: true },
  ]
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
  const { filters, place, stores } = view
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
    const oneStore = place.value in storeNames || stores.value.length < 2
    return [
      ...(onlyInstalled ? [] : [entry('installed', 'Installed'), entry('missing', 'Not installed')]),
      entry('unplayed', 'Not played yet'),
      ...(oneStore ? [] : ['line' as const, ...stores.value.map((store) => entry(store.id, store.name))]),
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
  { key: 'r', label: 'Refresh the library', run: refresh },
  { key: 'q', label: 'Quit Coundition', run: quit },
]

export function onShortcut(event: KeyboardEvent) {
  const run = event.ctrlKey && !event.altKey && !event.shiftKey ? shortcuts.find((shortcut) => shortcut.key === event.key.toLowerCase())?.run : undefined
  if (!run || (!connected.value.length && event.key !== 'q')) return
  event.preventDefault()
  run()
}

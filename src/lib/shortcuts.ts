import { nextTick } from 'vue'
import { useAccounts } from '../composables/useAccounts'
import { useQuit } from '../composables/useQuit'
import { useView } from '../composables/useView'

const { place, isList, refreshList } = useView()
const { connected } = useAccounts()

export async function focusSearch() {
  if (!isList.value) place.value = 'all'
  await nextTick()
  document.querySelector<HTMLInputElement>('#search')?.select()
}

export const shortcuts: { key: string; label: string; run: () => void }[] = [
  { key: '1', label: 'All games', run: () => (place.value = 'all') },
  { key: '2', label: 'Installed games', run: () => (place.value = 'installed') },
  { key: '3', label: 'Downloads', run: () => (place.value = 'downloads') },
  { key: '4', label: 'Connectors', run: () => (place.value = 'connectors') },
  { key: ',', label: 'Settings', run: () => (place.value = 'settings') },
  { key: 'f', label: 'Search games', run: focusSearch },
  { key: 'r', label: 'Refresh the library', run: refreshList },
  { key: 'q', label: 'Quit Coundition', run: () => useQuit().quit() },
]

export function onShortcut(event: KeyboardEvent) {
  const run = event.ctrlKey && !event.altKey && !event.shiftKey ? shortcuts.find((shortcut) => shortcut.key === event.key.toLowerCase())?.run : undefined
  if (!run || (!connected.value.length && event.key !== 'q')) return
  event.preventDefault()
  run()
}

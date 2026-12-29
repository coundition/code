import { nextTick } from 'vue'
import { usePlace } from '../composables/usePlace'
import { useQuit } from '../composables/useQuit'
import { useSettings } from '../composables/useSettings'
import { useSetup } from '../composables/useSetup'
import { useView } from '../composables/useView'

const { current } = usePlace()
const { place, isList, openScope, refreshList } = useView()
const { running: settingUp } = useSetup()
const { open: settingsOpen } = useSettings()

export async function focusSearch() {
  if (!isList.value) place.value = current.value ?? 'all'
  await nextTick()
  document.querySelector<HTMLInputElement>('#search')?.select()
}

export const shortcuts: { key: string; group: 'Go to' | 'Games' | 'App'; label: string; run: () => void }[] = [
  { key: '1', group: 'Go to', label: 'All games', run: () => openScope('all') },
  { key: '2', group: 'Go to', label: 'Installed games', run: () => openScope('installed') },
  { key: '3', group: 'Go to', label: 'Downloads', run: () => (place.value = 'downloads') },
  { key: '4', group: 'Go to', label: 'Connectors', run: () => (place.value = 'connectors') },
  { key: ',', group: 'Go to', label: 'Settings', run: () => (settingsOpen.value = true) },
  { key: 'f', group: 'Games', label: 'Search games', run: focusSearch },
  { key: 'r', group: 'Games', label: 'Refresh the library', run: refreshList },
  { key: 'q', group: 'App', label: 'Quit Coundition', run: () => useQuit().quit() },
]

export function onShortcut(event: KeyboardEvent) {
  const run = event.ctrlKey && !event.altKey && !event.shiftKey ? shortcuts.find((shortcut) => shortcut.key === event.key.toLowerCase())?.run : undefined
  if (!run || (settingUp.value && event.key !== 'q')) return
  event.preventDefault()
  settingsOpen.value = false
  run()
}

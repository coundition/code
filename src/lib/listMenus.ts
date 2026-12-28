import { FunnelX, LayoutGrid, List, RefreshCw, Search } from '@lucide/vue'
import { under, useMenu, type MenuEntry } from '../composables/useMenu'
import { useNetwork } from '../composables/useNetwork'
import type { CoverSize, Sort } from '../composables/useLook'
import { useView, type Filter } from '../composables/useView'
import { useSupport, type Way } from '../composables/useSupport'
import { focusSearch } from './shortcuts'

const view = useView()
const { online } = useNetwork()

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
  const [x, y] = under(event)
  const entries = choices.map(({ value, label }) => ({ label, checked: value === current, run: () => choose(value) }))
  useMenu().show(entries, x, y)
}

export const directionNames: Record<Sort, [string, string]> = {
  name: ['A to Z', 'Z to A'],
  played: ['Newest first', 'Oldest first'],
  size: ['Largest first', 'Smallest first'],
}

const coverNames: Record<CoverSize, string> = { small: 'Small', medium: 'Medium', large: 'Large' }

export function openSortMenu(event: MouseEvent) {
  const [x, y] = under(event)
  const { sort, reversed } = view
  const show = () => useMenu().show(entries(), x, y)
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
  const [x, y] = under(event)
  const { filters, scope, hidden } = view
  const show = () => useMenu().show(entries(), x, y)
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
    return [
      entry('favourite', 'Favourites'),
      ...(scope.value === 'installed' ? [] : [entry('missing', 'Not installed')]),
      entry('unplayed', 'Not played yet'),
      ...(hidden.value.length ? [entry('hidden', 'Hidden games')] : []),
      'line',
      { label: 'Clear filters', disabled: !filters.value.length, run: view.clearFilters },
    ]
  }
  show()
}

export function openUnsupportedMenu(event: MouseEvent) {
  const { showing, showAs, toggle } = useSupport()
  const [x, y] = under(event)
  const entry = (value: Way, label: string): MenuEntry => ({ label, checked: showing.value === value, run: () => showAs(value) })
  const entries = [entry('mixed', 'Show with other games'), entry('only', 'Show on their own')]
  if (showing.value !== 'none') entries.push('line', { label: 'Hide', run: toggle })
  useMenu().show(entries, x, y)
}

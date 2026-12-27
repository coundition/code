import { computed, ref, watch } from 'vue'
import type { Game, Store } from '../types/game'
import { connectable, storeNames } from '../lib/stores'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'
import { useSupport } from './useSupport'

export type Place = 'all' | 'installed' | 'updates' | 'downloads' | 'connectors' | 'settings' | Store
export type Sort = 'name' | 'played' | 'size'
export type Layout = 'covers' | 'table'
export type CoverSize = 'small' | 'medium' | 'large'
export type Filter = 'installed' | 'missing' | 'unplayed'

const { games, installed, updates, refreshing, refresh, find } = useLibrary()
const { cannotRun, visible } = useSupport()
const { downloads, waiting, resume } = useDownloads()
const { removing } = useGameActions()
const { online } = useNetwork()
const { say } = useNotice()
const { sessions, play } = useSessions()

const place = ref<Place>('all')
const layout = ref<Layout>(localStorage.getItem('layout') === 'table' ? 'table' : 'covers')
const sort = ref((localStorage.getItem('sort') as Sort | null) ?? 'name')
const reversed = ref(localStorage.getItem('reversed') === 'true')
const coverSize = ref((localStorage.getItem('cover-size') as CoverSize | null) ?? 'medium')
const filters = ref<Filter[]>([])
const showUnplayable = ref(false)
const search = ref('')
const selectedId = ref(localStorage.getItem('selected'))
const dialog = ref<'install' | 'uninstall' | 'about' | null>(null)

watch(layout, (value) => localStorage.setItem('layout', value))
watch(sort, (value) => localStorage.setItem('sort', value))
watch(reversed, (value) => localStorage.setItem('reversed', String(value)))
watch(coverSize, (value) => localStorage.setItem('cover-size', value))
watch(place, () => {
  clearFilters()
  showUnplayable.value = false
})
watch(selectedId, (value) => localStorage.setItem('selected', value ?? ''))
watch(search, (value) => {
  if (value && !isList.value) place.value = 'all'
})

const isList = computed(() => !['downloads', 'connectors', 'settings'].includes(place.value))

const stores = computed(() =>
  (Object.keys(storeNames) as Store[])
    .map((id) => ({ id, name: storeNames[id], count: visible.value.filter((game) => game.store === id).length }))
    .filter((store) => games.value.some((game) => game.store === store.id)),
)

const listStores = computed(() => {
  const one = connectable.filter((store) => store === place.value)
  return one.length ? one : connectable
})
const listRefreshing = computed(() => listStores.value.some((store) => refreshing.value.includes(store)))
const refreshList = () => Promise.all(listStores.value.map(refresh))

const list = computed(() => {
  if (place.value === 'all' || !isList.value) return games.value
  if (place.value === 'installed') return installed.value
  if (place.value === 'updates') return updates.value
  return games.value.filter((game) => game.store === place.value)
})

const opposite: Partial<Record<Filter, Filter>> = { installed: 'missing', missing: 'installed' }

function open(next: Place) {
  place.value = next
  showUnplayable.value = false
}

function toggleFilter(filter: Filter) {
  filters.value = filters.value.includes(filter)
    ? filters.value.filter((other) => other !== filter)
    : [...filters.value.filter((other) => other !== opposite[filter]), filter]
}

function clearFilters() {
  filters.value = []
}

function passes(game: Game) {
  const on = filters.value
  if (on.includes('installed') && !game.installed) return false
  if (on.includes('missing') && game.installed) return false
  return !(on.includes('unplayed') && game.played)
}

const weight = (game: Game) => (sort.value === 'size' ? (game.installed?.size ?? 0) : (game.played?.last ?? 0))

const unplayable = computed(() => list.value.filter(cannotRun))
watch(unplayable, (found) => {
  if (!found.length) showUnplayable.value = false
})

const matches = (game: Game) => passes(game) && game.title.toLowerCase().includes(search.value.trim().toLowerCase())
const hidesMatches = computed(() => !showUnplayable.value && unplayable.value.some(matches))

const shown = computed(() => {
  const found = list.value.filter((game) => cannotRun(game) === showUnplayable.value && matches(game))
  const way = reversed.value ? -1 : 1
  return found.sort((a, b) => {
    const byTitle = a.title.localeCompare(b.title)
    if (sort.value === 'name') return way * byTitle
    const [first, second] = [weight(a), weight(b)]
    if (!first || !second) return second - first || byTitle
    return way * (second - first) || byTitle
  })
})

const selected = computed(() => find(selectedId.value ?? ''))

function select(game: Game | null) {
  selectedId.value = game?.id ?? null
}

function showGame(game: Game) {
  select(game)
  showUnplayable.value = false
  clearFilters()
  search.value = ''
  place.value = 'all'
}

function activate(game: Game) {
  select(game)
  const paused = downloads.value[game.id]?.state === 'paused' && !waiting.value.includes(game.id)
  if (sessions.value[game.id] || removing.value.includes(game.id) || (downloads.value[game.id] && !paused)) return
  if (!online.value && (paused || !(game.installed || game.needs_launcher))) return say("You're offline. Try again once you're back online.")
  if (paused) return resume(game.id)
  if (game.installed) play(game.id)
  else if (!game.needs_launcher) dialog.value = 'install'
}

export const useView = () => ({
  place,
  open,
  isList,
  layout,
  coverSize,
  sort,
  reversed,
  filters,
  toggleFilter,
  clearFilters,
  search,
  dialog,
  stores,
  listRefreshing,
  refreshList,
  unplayable,
  showUnplayable,
  hidesMatches,
  shown,
  selected,
  select,
  showGame,
  activate,
})

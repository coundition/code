import { computed, ref, watch } from 'vue'
import type { Game, Store } from '../types/game'
import { storeNames } from '../lib/stores'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'

export type Place = 'all' | 'installed' | 'updates' | 'downloads' | 'connectors' | 'settings' | Store
export type Sort = 'name' | 'played' | 'size'
export type Layout = 'covers' | 'table'

const { games, installed, updates, find } = useLibrary()
const { downloads, waiting, resume } = useDownloads()
const { online } = useNetwork()
const { say } = useNotice()
const { sessions, play } = useSessions()

const place = ref<Place>('all')
const layout = ref<Layout>(localStorage.getItem('layout') === 'table' ? 'table' : 'covers')
const sort = ref((localStorage.getItem('sort') as Sort | null) ?? 'name')
const search = ref('')
const selectedId = ref(localStorage.getItem('selected'))
const dialog = ref<'install' | 'uninstall' | 'about' | null>(null)

watch(layout, (value) => localStorage.setItem('layout', value))
watch(sort, (value) => localStorage.setItem('sort', value))
watch(selectedId, (value) => localStorage.setItem('selected', value ?? ''))
watch(search, (value) => {
  if (value && !isList.value) place.value = 'all'
})

const isList = computed(() => !['downloads', 'connectors', 'settings'].includes(place.value))

const stores = computed(() =>
  (Object.keys(storeNames) as Store[])
    .map((id) => ({ id, name: storeNames[id], count: games.value.filter((game) => game.store === id).length }))
    .filter((store) => store.count),
)

const list = computed(() => {
  if (place.value === 'all' || !isList.value) return games.value
  if (place.value === 'installed') return installed.value
  if (place.value === 'updates') return updates.value
  return games.value.filter((game) => game.store === place.value)
})

const weight = (game: Game) => (sort.value === 'size' ? (game.installed?.size ?? 0) : (game.played?.last ?? 0))

const shown = computed(() => {
  const words = search.value.trim().toLowerCase()
  const found = words ? list.value.filter((game) => game.title.toLowerCase().includes(words)) : list.value
  return [...found].sort((a, b) => (sort.value === 'name' ? 0 : weight(b) - weight(a)) || a.title.localeCompare(b.title))
})

const selected = computed(() => find(selectedId.value ?? ''))

function select(game: Game | null) {
  selectedId.value = game?.id ?? null
}

function showGame(game: Game) {
  select(game)
  place.value = 'all'
}

function activate(game: Game) {
  select(game)
  const paused = downloads.value[game.id]?.state === 'paused' && !waiting.value.includes(game.id)
  if (sessions.value[game.id] || (downloads.value[game.id] && !paused)) return
  if (!online.value && (paused || !(game.installed || game.needs_launcher))) return say("You're offline. Try again when the connection is back.")
  if (paused) return resume(game.id)
  if (game.installed) play(game.id)
  else if (!game.needs_launcher) dialog.value = 'install'
}

export const useView = () => ({
  place,
  isList,
  layout,
  sort,
  search,
  dialog,
  stores,
  shown,
  selected,
  select,
  showGame,
  activate,
})

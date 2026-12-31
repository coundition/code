import { computed, ref, watch } from 'vue'
import type { Game, Store } from '../types/game'
import { inOrder } from '../lib/order'
import { connectable, storeNames } from '../lib/stores'
import { useCollections } from './useCollections'
import { useDownloads } from './useDownloads'
import { useFaces } from './useFaces'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { useLook } from './useLook'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'
import { usePersonal } from './usePersonal'
import { usePlace, type Place } from './usePlace'
import { useSessions } from './useSessions'
import { useSupport } from './useSupport'

export type Filter = 'favourite' | 'missing' | 'unplayed'
export type Scope = 'all' | 'installed'

const { place, shop, current } = usePlace()
const { games, refreshing, refresh, find } = useLibrary()
const { showing, canInstall, isUnsupported, visible, leaveOnly } = useSupport()
const { downloads, waiting, resume } = useDownloads()
const { removing } = useGameActions()
const { online } = useNetwork()
const { say } = useNotice()
const { sessions, play } = useSessions()
const { layout, sort, reversed, coverSize } = useLook()
const { isFavourite, isHidden } = usePersonal()
const { collections, isIn } = useCollections()
const { faceOf, isFace, hidden, playedOf, mustAsk } = useFaces()

const scope = ref<Scope>('all')
const filters = ref<Filter[]>([])
const search = ref('')
const selectedId = ref(localStorage.getItem('selected'))
const dialog = ref<'choose' | 'install' | 'uninstall' | 'about' | 'settings' | 'rockstar' | 'dlc' | null>(null)
const startingId = ref('')

watch(place, () => {
  clearFilters()
  leaveOnly()
})
watch(scope, () => (filters.value = filters.value.filter((filter) => filter !== 'missing')))
watch(selectedId, (value) => localStorage.setItem('selected', value ?? ''))
watch(search, (value) => {
  if (value && !isList.value) place.value = current.value ?? 'all'
})

const isList = computed(() => !shop.value && !['downloads', 'connectors'].includes(place.value))
const merged = computed(() => isList.value && !(place.value in storeNames))
const collection = computed(() => collections.value.find(({ id }) => place.value === `in:${id}`))
watch(collection, (now, before) => {
  if (before && !now && place.value === `in:${before.id}`) place.value = 'all'
})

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

watch(hidden, (found) => {
  if (!found.length && place.value === 'hidden') place.value = 'all'
})

const list = computed(() => {
  if (place.value === 'hidden') return hidden.value
  if (place.value in storeNames) return games.value.filter((game) => game.store === place.value)
  const faces = games.value.filter(isFace)
  return collection.value ? faces.filter((game) => isIn(collection.value!, game)) : faces
})

const scopes = computed(() => [
  { value: 'all' as const, label: `All ${list.value.filter((game) => visible.value.includes(game)).length}` },
  { value: 'installed' as const, label: `Installed ${list.value.filter((game) => game.installed && !isHidden(game)).length}` },
])

function openScope(next: Scope) {
  scope.value = next
  open('all')
}

function open(next: Place) {
  place.value = next
  leaveOnly()
}

function toggleFilter(filter: Filter) {
  filters.value = filters.value.includes(filter)
    ? filters.value.filter((other) => other !== filter)
    : [...filters.value, filter]
}

function clearFilters() {
  filters.value = []
}

function passes(game: Game) {
  const on = filters.value
  const inHidden = place.value === 'hidden'
  if (isHidden(game) !== inHidden) return false
  if (on.includes('favourite') && !isFavourite(game)) return false
  if (scope.value === 'installed' && !inHidden && showing.value !== 'only' && !game.installed) return false
  if (on.includes('missing') && game.installed) return false
  return !(on.includes('unplayed') && playedOf(game, merged.value))
}

const unsupported = computed(() => list.value.filter((game) => isUnsupported(game) && !isHidden(game)))
const hidesHere = computed(() => list.value.some(isHidden))
watch(unsupported, (found) => {
  if (!found.length) leaveOnly()
})

const matches = (game: Game) => passes(game) && game.title.toLowerCase().includes(search.value.trim().toLowerCase())
const hidesMatches = computed(() => showing.value === 'none' && unsupported.value.some(matches))

const shown = computed(() => {
  const fits = (game: Game) => place.value === 'hidden' || showing.value === 'mixed' || isUnsupported(game) === (showing.value === 'only')
  const found = list.value.filter((game) => fits(game) && matches(game))
  return inOrder(found, merged.value)
})

const selected = computed(() => {
  const game = find(selectedId.value ?? '')
  return game && merged.value ? faceOf(game) : current.value && game?.store !== current.value ? undefined : game
})
const starting = computed(() => find(startingId.value))

function select(game: Game | null) {
  selectedId.value = game?.id ?? null
}

function showGame(game: Game) {
  select(game)
  leaveOnly()
  clearFilters()
  search.value = ''
  if (!game.installed) scope.value = 'all'
  place.value = isHidden(game) ? 'hidden' : isFace(game) ? 'all' : game.store
}

function begin(game: Game) {
  startingId.value = game.id
  if (game.installed) play(game.id)
  else dialog.value = 'install'
}

function activate(game: Game, anyCopy = merged.value) {
  select(game)
  const paused = downloads.value[game.id]?.state === 'paused' && !waiting.value.includes(game.id)
  if (sessions.value[game.id] || removing.value.includes(game.id) || (downloads.value[game.id] && !paused)) return
  if (!online.value && (paused || !(game.installed || !canInstall(game)))) return say("You're offline. Try again once you're back online.")
  if (paused) return resume(game.id)
  if (anyCopy && mustAsk(game)) {
    startingId.value = game.id
    dialog.value = 'choose'
  } else if (game.installed || canInstall(game)) begin(game)
}

export const useView = () => ({
  place,
  open,
  scope,
  scopes,
  openScope,
  isList,
  merged,
  collection,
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
  unsupported,
  hidesHere,
  hidesMatches,
  shown,
  selected,
  starting,
  begin,
  select,
  showGame,
  activate,
})

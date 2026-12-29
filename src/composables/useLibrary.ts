import { computed, ref } from 'vue'
import { backend } from '../lib/backend'
import { connectable } from '../lib/stores'
import type { Connectable, Game, Store } from '../types/game'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'

const games = ref<Game[]>([])
const onDisk = ref<string[]>([])
const refreshing = ref<Store[]>([])
const problems = ref<Partial<Record<Connectable, string>>>({})
const problem = computed(() => [...new Set(Object.values(problems.value))].join(' '))
const again = new Set<Connectable>()
const checking = new Set<Connectable>()
const installed = computed(() => games.value.filter((game) => game.installed))
const updates = computed(() => games.value.filter(hasUpdate))

const { fail } = useNotice()
const { check } = useNetwork()

const OFFLINE = "You're offline. Your games will load once you're back online."

async function reload() {
  games.value = await backend.cachedLibrary()
  onDisk.value = await backend.gamesOnDisk().catch(() => [])
}

async function report(store: Connectable, text: string) {
  const online = await check()
  problems.value[store] = online ? text : OFFLINE
  if (online && games.value.length) fail(problem.value)
}

async function checkSupport(store: Connectable) {
  if (checking.has(store)) return
  checking.add(store)
  const changed = await backend.checkSupport(store).catch(() => false)
  checking.delete(store)
  if (changed) await reload()
}

async function refresh(store: Connectable) {
  if (refreshing.value.includes(store)) {
    again.add(store)
    return
  }
  refreshing.value.push(store)
  delete problems.value[store]
  try {
    await backend.refreshLibrary(store)
    await reload()
    checkSupport(store)
  } catch (error) {
    await report(store, String(error))
  } finally {
    refreshing.value = refreshing.value.filter((other) => other !== store)
  }
  if (again.delete(store)) await refresh(store)
}

const refreshAll = () => Promise.all(connectable.map(refresh))

async function start() {
  await reload()
  if (await check()) await refreshAll()
  else for (const store of connectable) problems.value[store] = OFFLINE
}

const find = (id: string) => games.value.find((game) => game.id === id)

export const isOnDisk = (game: Game) => !game.installed && onDisk.value.includes(game.id)

export const hasUpdate = (game: Game) => !!game.installed?.outdated

export const useLibrary = () => ({ games, installed, updates, refreshing, problem, start, reload, refresh, refreshAll, find })

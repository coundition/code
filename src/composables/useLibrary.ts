import { computed, ref } from 'vue'
import { backend } from '../lib/backend'
import type { Game } from '../types/game'
import { useNotice } from './useNotice'

const games = ref<Game[]>([])
const refreshing = ref(false)
const problem = ref<string | null>(null)
const installed = computed(() => games.value.filter((game) => game.installed))
const updates = computed(() => games.value.filter(hasUpdate))

const { fail } = useNotice()

async function reload() {
  games.value = await backend.cachedLibrary()
}

async function refresh() {
  if (refreshing.value) return
  refreshing.value = true
  problem.value = null
  try {
    games.value = await backend.refreshLibrary()
  } catch (error) {
    problem.value = String(error)
    if (games.value.length) fail(error)
  } finally {
    refreshing.value = false
  }
}

async function start() {
  await reload()
  await refresh()
}

function clear() {
  games.value = []
  problem.value = null
}

const find = (id: string) => games.value.find((game) => game.id === id)

export function hasUpdate(game: Game) {
  return !!game.installed && !!game.latest_version && game.installed.version !== game.latest_version
}

export const useLibrary = () => ({ games, installed, updates, refreshing, problem, start, reload, refresh, clear, find })

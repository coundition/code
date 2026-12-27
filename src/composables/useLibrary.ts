import { computed, ref } from 'vue'
import { backend } from '../lib/backend'
import type { Game } from '../types/game'
import { useNotice } from './useNotice'

const games = ref<Game[]>([])
const refreshing = ref(false)
const problem = ref<string | null>(null)
let again = false
const installed = computed(() => games.value.filter((game) => game.installed))
const updates = computed(() => games.value.filter(hasUpdate))

const { fail } = useNotice()

async function reload() {
  games.value = await backend.cachedLibrary()
}

function report(text: string) {
  problem.value = text
  if (games.value.length) fail(text)
}

async function refresh() {
  if (refreshing.value) {
    again = true
    return
  }
  refreshing.value = true
  problem.value = null
  try {
    const { games: found, problems } = await backend.refreshLibrary()
    games.value = found
    if (problems.length) report(problems.join(' '))
  } catch (error) {
    report(String(error))
  } finally {
    refreshing.value = false
  }
  if (again) {
    again = false
    await refresh()
  }
}

async function start() {
  await reload()
  await refresh()
}

const find = (id: string) => games.value.find((game) => game.id === id)

export const hasUpdate = (game: Game) => !!game.installed?.outdated

export const useLibrary = () => ({ games, installed, updates, refreshing, problem, start, reload, refresh, find })

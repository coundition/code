import { computed, ref } from 'vue'
import { backend } from '../lib/backend'
import type { Game } from '../types/game'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'

const games = ref<Game[]>([])
const refreshing = ref(false)
const problem = ref<string | null>(null)
let again = false
const installed = computed(() => games.value.filter((game) => game.installed))
const updates = computed(() => games.value.filter(hasUpdate))

const { fail } = useNotice()
const { check } = useNetwork()

const OFFLINE = "You're offline. Your games load when the connection is back."

async function reload() {
  games.value = await backend.cachedLibrary()
}

async function report(text: string) {
  if (!(await check())) {
    problem.value = OFFLINE
    return
  }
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
    if (problems.length) await report(problems.join(' '))
  } catch (error) {
    await report(String(error))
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
  if (await check()) await refresh()
  else problem.value = OFFLINE
}

const find = (id: string) => games.value.find((game) => game.id === id)

export const hasUpdate = (game: Game) => !!game.installed?.outdated

export const useLibrary = () => ({ games, installed, updates, refreshing, problem, start, reload, refresh, find })

import { ref, watch } from 'vue'
import { backend } from '../lib/backend'
import type { Dlc, Game } from '../types/game'
import { useLibrary } from './useLibrary'

const known = ref<Record<string, Dlc[]>>({})
const asked = new Set<string>()
const { games } = useLibrary()

async function load() {
  known.value = await backend.knownDlc().catch(() => known.value)
}

async function check(id: string) {
  if (asked.has(id)) return
  asked.add(id)
  try {
    known.value[id] = await backend.refreshDlc(id)
  } catch {
    asked.delete(id)
  }
}

function dlcOf(game: Game) {
  const list = known.value[game.id] ?? []
  return list.some((dlc) => dlc.downloadable) ? list : []
}

watch(games, load)

export const useDlc = () => ({ dlcOf, check })

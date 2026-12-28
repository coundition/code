import { computed } from 'vue'
import type { Game } from '../types/game'
import { useLibrary } from './useLibrary'

const { games } = useLibrary()

const plain = (title: string) => title.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '')

const groups = computed(() => {
  const byTitle = new Map<string, Game[]>()
  for (const game of games.value) {
    const key = plain(game.title) || game.id
    byTitle.set(key, [...(byTitle.get(key) ?? []), game])
  }
  const byId = new Map<string, Game[]>()
  for (const copies of byTitle.values()) {
    const onePerStore = new Set(copies.map((game) => game.store)).size === copies.length
    for (const game of copies) byId.set(game.id, onePerStore ? copies : [game])
  }
  return byId
})

const copiesOf = (game: Game) => groups.value.get(game.id) ?? [game]

export const useCopies = () => ({ copiesOf })

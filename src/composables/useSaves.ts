import { computed, ref } from 'vue'
import { backend, onSaves } from '../lib/backend'
import type { Game, SavesUpdate } from '../types/game'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'

type Conflict = Extract<SavesUpdate, { kind: 'conflict' }>

const conflicts = ref<Conflict[]>([])
const { find } = useLibrary()
const { fail } = useNotice()
const { play } = useSessions()

const conflict = computed(() => {
  const first = conflicts.value[0]
  const game = first && find(first.id)
  return game ? { game, times: first.times, play: first.play } : null
})

const close = () => conflicts.value.shift()

function onUpdate(update: SavesUpdate) {
  if (update.kind === 'problem') fail(`${find(update.id)?.title ?? 'The game'}: ${update.text}`)
  else conflicts.value = [...conflicts.value.filter(({ id }) => id !== update.id), update]
}

async function settle(game: Game, keep: 'computer' | 'cloud', start: boolean) {
  close()
  try {
    await backend.settleSaves(game.id, keep)
    if (start) play(game.id)
  } catch (error) {
    fail(`${game.title}: ${error}`)
  }
}

const start = () => onSaves(onUpdate)

export const useSaves = () => ({ conflict, start, close, settle })

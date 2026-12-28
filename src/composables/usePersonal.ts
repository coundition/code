import { ref } from 'vue'
import { backend } from '../lib/backend'
import type { Choices, Game, Personal } from '../types/game'
import { useCopies } from './useCopies'
import { useNotice } from './useNotice'

const personal = ref<Personal>({ games: {}, collections: [] })

const { copiesOf } = useCopies()
const { fail } = useNotice()

async function load() {
  personal.value = await backend.personal()
}

const save = () => backend.savePersonal(personal.value).catch(fail)

const choicesOf = (game: Game) => personal.value.games[game.id] ?? {}
const isFavourite = (game: Game) => copiesOf(game).some((copy) => choicesOf(copy).favourite)
const isHidden = (game: Game) => copiesOf(game).some((copy) => choicesOf(copy).hidden)
const preferredOf = (game: Game) => copiesOf(game).find((copy) => choicesOf(copy).preferred) ?? null

function change(game: Game, part: Partial<Choices>) {
  for (const copy of copiesOf(game)) personal.value.games[copy.id] = { ...choicesOf(copy), ...part }
  return save()
}

function prefer(game: Game, id: string | null) {
  for (const copy of copiesOf(game)) personal.value.games[copy.id] = { ...choicesOf(copy), preferred: copy.id === id }
  return save()
}

export const usePersonal = () => ({ personal, load, save, choicesOf, isFavourite, isHidden, preferredOf, change, prefer })

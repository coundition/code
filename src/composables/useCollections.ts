import { computed, ref } from 'vue'
import type { Collection, Game } from '../types/game'
import { useCopies } from './useCopies'
import { usePersonal } from './usePersonal'

type Dialog = { kind: 'new'; game: Game } | { kind: 'rename' | 'delete'; collection: Collection }

const { personal, save } = usePersonal()
const { copiesOf } = useCopies()

const dialog = ref<Dialog | null>(null)
const collections = computed(() => [...personal.value.collections].sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true })))

const isIn = (collection: Collection, game: Game) => copiesOf(game).some((copy) => collection.games.includes(copy.id))

function toggle(collection: Collection, game: Game) {
  const ids = copiesOf(game).map((copy) => copy.id)
  const others = collection.games.filter((id) => !ids.includes(id))
  collection.games = isIn(collection, game) ? others : [...others, ...ids]
  return save()
}

function create(name: string, game: Game) {
  personal.value.collections.push({ id: Date.now().toString(36), name, games: copiesOf(game).map((copy) => copy.id) })
  return save()
}

function rename(collection: Collection, name: string) {
  collection.name = name
  return save()
}

function remove(collection: Collection) {
  personal.value.collections = personal.value.collections.filter((other) => other.id !== collection.id)
  return save()
}

export const useCollections = () => ({ collections, dialog, isIn, toggle, create, rename, remove })

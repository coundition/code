import { useLook } from '../composables/useLook'
import { usePersonal } from '../composables/usePersonal'
import type { Game } from '../types/game'

const { sort, reversed } = useLook()
const { isFavourite } = usePersonal()

const weight = (game: Game) => (sort.value === 'size' ? (game.installed?.size ?? 0) : (game.played?.last ?? 0))

export function inOrder(games: Game[]) {
  const way = reversed.value ? -1 : 1
  return games.sort((a, b) => {
    const favourites = Number(isFavourite(b)) - Number(isFavourite(a))
    if (favourites) return favourites
    const byTitle = a.title.localeCompare(b.title)
    if (sort.value === 'name') return way * byTitle
    const [first, second] = [weight(a), weight(b)]
    if (!first || !second) return second - first || byTitle
    return way * (second - first) || byTitle
  })
}

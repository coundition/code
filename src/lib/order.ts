import { useFaces } from '../composables/useFaces'
import { useLook } from '../composables/useLook'
import { usePersonal } from '../composables/usePersonal'
import type { Game } from '../types/game'

const { sort, reversed } = useLook()
const { isFavourite } = usePersonal()
const { playedOf } = useFaces()

const weight = (game: Game, together: boolean) => (sort.value === 'size' ? (game.installed?.size ?? 0) : (playedOf(game, together)?.last ?? 0))

export function inOrder(games: Game[], together: boolean) {
  const way = reversed.value ? -1 : 1
  return games.sort((a, b) => {
    const favourites = Number(isFavourite(b)) - Number(isFavourite(a))
    if (favourites) return favourites
    const byTitle = a.title.localeCompare(b.title)
    if (sort.value === 'name') return way * byTitle
    const [first, second] = [weight(a, together), weight(b, together)]
    if (!first || !second) return second - first || byTitle
    return way * (second - first) || byTitle
  })
}

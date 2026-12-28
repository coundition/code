import { computed } from 'vue'
import type { Game } from '../types/game'
import { useCopies } from './useCopies'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { usePersonal } from './usePersonal'
import { useSessions } from './useSessions'
import { useSupport } from './useSupport'

const { copiesOf } = useCopies()
const { games } = useLibrary()
const { isHidden, preferredOf } = usePersonal()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { removing } = useGameActions()
const { canInstall } = useSupport()

function rank(game: Game) {
  if (sessions.value[game.id]) return 0
  if (game.installed) return 1
  if (downloads.value[game.id]) return 2
  return canInstall(game) ? 3 : 4
}

function faceOf(game: Game): Game {
  const preferred = preferredOf(game)?.id
  return copiesOf(game).reduce((best, copy) => {
    const ahead = rank(copy) - rank(best)
    return ahead < 0 || (!ahead && copy.id === preferred) ? copy : best
  })
}

const isFace = (game: Game) => faceOf(game).id === game.id
const hidden = computed(() => games.value.filter((game) => isFace(game) && isHidden(game)))

function playedOf(game: Game, together: boolean) {
  const times = (together ? copiesOf(game) : [game]).flatMap((copy) => copy.played ?? [])
  if (!times.length) return null
  return { last: Math.max(...times.map(({ last }) => last)), seconds: times.reduce((sum, { seconds }) => sum + seconds, 0) }
}

function startable(game: Game) {
  const free = copiesOf(game).filter((copy) => !downloads.value[copy.id] && !removing.value.includes(copy.id))
  const installed = free.filter((copy) => copy.installed)
  return installed.length ? installed : free.filter(canInstall)
}

function mustAsk(game: Game) {
  const found = startable(game)
  return found.length > 1 && !found.some((copy) => copy.id === preferredOf(game)?.id)
}

export const useFaces = () => ({ faceOf, isFace, hidden, playedOf, startable, mustAsk })

import { computed } from 'vue'
import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'

const { games } = useLibrary()
const { downloads } = useDownloads()

const cannotRun = (game: Game) => (game.linux === 'blocked' || !!game.needs_launcher) && !game.installed && !downloads.value[game.id]
const visible = computed(() => games.value.filter((game) => !cannotRun(game)))

export const useSupport = () => ({ cannotRun, visible })

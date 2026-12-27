import { computed, ref, watch } from 'vue'
import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'

const { games } = useLibrary()
const { downloads } = useDownloads()

const showUnplayable = ref(localStorage.getItem('show-unplayable') === 'true')
const cannotRun = (game: Game) => (game.linux === 'blocked' || !!game.needs_launcher) && !game.installed && !downloads.value[game.id]
const visible = computed(() => (showUnplayable.value ? games.value : games.value.filter((game) => !cannotRun(game))))

watch(showUnplayable, (value) => localStorage.setItem('show-unplayable', String(value)))

export const useSupport = () => ({ showUnplayable, cannotRun, visible })

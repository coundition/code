import { computed, ref, watch } from 'vue'
import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'

const { games } = useLibrary()
const { downloads } = useDownloads()

const showUnsupported = ref(localStorage.getItem('show-unsupported') === 'true')
const cannotRun = (game: Game) => game.unsupported && !game.installed && !downloads.value[game.id]
const visible = computed(() => (showUnsupported.value ? games.value : games.value.filter((game) => !cannotRun(game))))

watch(showUnsupported, (value) => localStorage.setItem('show-unsupported', String(value)))

export const useSupport = () => ({ showUnsupported, cannotRun, visible })

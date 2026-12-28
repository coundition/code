import { computed, ref, watch } from 'vue'
import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'
import { usePersonal } from './usePersonal'

export type Way = 'mixed' | 'only'

const { games } = useLibrary()
const { downloads } = useDownloads()
const { isHidden } = usePersonal()

const way = ref<Way>(localStorage.getItem('unsupported-way') === 'only' ? 'only' : 'mixed')
const showing = ref<Way | 'none'>(localStorage.getItem('unsupported-shown') === 'true' ? 'mixed' : 'none')

watch(way, (value) => localStorage.setItem('unsupported-way', value))
watch(showing, (value) => localStorage.setItem('unsupported-shown', String(value === 'mixed')))

const canInstall = (game: Game) => !game.needs_launcher && game.linux !== 'blocked'
const isUnsupported = (game: Game) => (!canInstall(game) || game.linux === 'unsupported') && !game.installed && !downloads.value[game.id]
const visible = computed(() => games.value.filter((game) => !isHidden(game) && (showing.value === 'mixed' || !isUnsupported(game))))

function toggle() {
  showing.value = showing.value === 'none' ? way.value : 'none'
}

function showAs(next: Way) {
  way.value = next
  showing.value = next
}

function leaveOnly() {
  if (showing.value === 'only') showing.value = 'none'
}

export const useSupport = () => ({ way, showing, canInstall, isUnsupported, visible, toggle, showAs, leaveOnly })

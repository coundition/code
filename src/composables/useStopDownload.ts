import { computed, ref } from 'vue'
import type { Game } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'

const askedId = ref('')
const { cancel } = useDownloads()
const { find } = useLibrary()

const asked = computed(() => find(askedId.value))
const closeStop = () => (askedId.value = '')

function askStop(game: Game) {
  if (game.installed) cancel(game.id)
  else askedId.value = game.id
}

export const useStopDownload = () => ({ asked, askStop, closeStop })

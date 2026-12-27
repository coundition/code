import { computed, ref, watch } from 'vue'
import { backend, onObstacle } from '../lib/backend'
import type { Obstacle } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'
import { useSessions } from './useSessions'

const obstacle = ref<Obstacle | null>(null)
const { sessions } = useSessions()
const { downloads } = useDownloads()
const { find } = useLibrary()
const { fail } = useNotice()

const names = computed(() => {
  const ids =
    obstacle.value === 'game'
      ? Object.keys(sessions.value)
      : Object.keys(downloads.value).filter((id) => downloads.value[id].state !== 'paused')
  return ids.map((id) => find(id)?.title ?? 'A game')
})

watch(names, (value) => {
  if (!value.length) obstacle.value = null
})

const start = () => onObstacle((found) => (obstacle.value = found))
const quit = (stopDownloads = false) => backend.quit(stopDownloads).catch(fail)

export const useQuit = () => ({ obstacle, names, start, quit })

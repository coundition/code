import { computed, watch } from 'vue'
import { useDownloads } from './useDownloads'
import { useGameActions } from './useGameActions'
import { useLibrary } from './useLibrary'
import { useNetwork } from './useNetwork'
import { usePersonal } from './usePersonal'
import { useSessions } from './useSessions'

const { updates } = useLibrary()
const { choicesOf } = usePersonal()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { removing, update } = useGameActions()
const { online } = useNetwork()
const tried = new Set<string>()

const due = computed(() =>
  online.value
    ? updates.value.filter((game) => choicesOf(game).auto_update && !sessions.value[game.id] && !downloads.value[game.id] && !removing.value.includes(game.id))
    : [],
)

const start = () =>
  watch(
    due,
    (games) => {
      for (const game of games) {
        const key = `${game.id} ${game.installed!.version}`
        if (tried.has(key)) continue
        tried.add(key)
        update(game)
      }
    },
    { immediate: true },
  )

export const useAutoUpdate = () => ({ start })

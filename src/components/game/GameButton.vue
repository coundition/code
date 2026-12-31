<script setup lang="ts">
import { computed, type Component } from 'vue'
import { Download, Pause, Play, Square } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { useNetwork } from '../../composables/useNetwork'
import { isBusy, useSessions } from '../../composables/useSessions'
import { statusOf, waitingFor } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import type { Game } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import IconButton from '../ui/IconButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'

interface Action {
  label: string
  icon: Component
  look?: 'main' | 'play'
  run?: () => void
  download?: boolean
}

const props = defineProps<{ game: Game; bare?: boolean; progress?: boolean }>()
const { downloads, percentOf, pause, resume } = useDownloads()
const { sessions, stop } = useSessions()
const { removing } = useGameActions()
const { activate } = useView()
const { online } = useNetwork()

const busy = (label: string): Action => ({ label, icon: LoaderMark })

const action = computed<Action>(() => {
  const { game } = props
  const session = sessions.value[game.id]
  const download = downloads.value[game.id]
  const waiting = waitingFor(game)
  if (isBusy(session)) return busy(statusOf(game))
  if (session) return { label: 'Stop', icon: Square, run: () => stop(game.id) }
  if (waiting) return busy(waiting)
  if (download?.state === 'paused') return { label: 'Resume', icon: Play, look: 'main', download: true, run: () => resume(game.id) }
  if (download) return { label: 'Pause', icon: Pause, run: () => pause(game.id) }
  if (removing.value.includes(game.id)) return busy('Uninstalling')
  if (game.installed) return { label: 'Play', icon: Play, look: 'play', run: () => activate(game) }
  return { label: 'Install', icon: Download, look: 'main', download: true, run: () => activate(game) }
})
const percent = computed(() => (props.progress && action.value.label === 'Pause' ? Math.floor(percentOf(props.game.id)) : 0))
const solid = computed(() => !!action.value.run && action.value.icon !== Download)
const disabled = computed(() => !action.value.run || (action.value.download && !online.value))
</script>

<template>
  <IconButton v-if="bare" small :label="`${action.label} ${game.title}`" :icon="action.icon" :size="action.run ? 13 : 15" :solid="solid" :disabled="disabled" @click="action.run?.()" />
  <BaseButton
    v-else
    :look="action.look"
    :icon="action.icon"
    :icon-size="action.run ? 13 : 15"
    :solid="solid"
    :class="{ fill: percent }"
    :style="{ '--done': `${percent}%` }"
    :disabled="disabled"
    :aria-label="`${action.label} ${game.title}`"
    @click="action.run?.()"
  >
    {{ action.label }}{{ percent ? ` (${percent}%)` : '' }}
  </BaseButton>
</template>

<style scoped>
.fill {
  background: linear-gradient(90deg, color-mix(in srgb, var(--load) 45%, var(--raised)) var(--done), var(--raised) var(--done));
}
</style>

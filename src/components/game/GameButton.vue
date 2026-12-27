<script setup lang="ts">
import { computed, type Component } from 'vue'
import { Download, LoaderCircle, Pause, Play, Square } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { waitingFor } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import type { Game } from '../../types/game'

interface Action {
  label: string
  icon: Component
  look?: string
  run?: () => void
  download?: boolean
}

const props = defineProps<{ game: Game; bare?: boolean; progress?: boolean }>()
const { downloads, percentOf, pause, resume } = useDownloads()
const { sessions, stop } = useSessions()
const { removing } = useGameActions()
const { activate } = useView()
const { online } = useNetwork()

const busy = (label: string): Action => ({ label, icon: LoaderCircle })

const action = computed<Action>(() => {
  const { game } = props
  const session = sessions.value[game.id]
  const download = downloads.value[game.id]
  const waiting = waitingFor(game)
  if (session === 'starting') return busy('Starting')
  if (session) return { label: 'Stop', icon: Square, run: () => stop(game.id) }
  if (waiting) return busy(waiting)
  if (download?.state === 'paused') return { label: 'Resume', icon: Play, look: 'main', download: true, run: () => resume(game.id) }
  if (download) return { label: 'Pause', icon: Pause, run: () => pause(game.id) }
  if (removing.value.includes(game.id)) return busy('Uninstalling')
  if (game.installed) return { label: 'Play', icon: Play, look: 'play', run: () => activate(game) }
  return { label: 'Install', icon: Download, look: 'main', download: true, run: () => activate(game) }
})
const percent = computed(() => (props.progress && action.value.label === 'Pause' ? Math.floor(percentOf(props.game.id)) : 0))
const solid = computed(() => action.value.run && action.value.icon !== Download)
</script>

<template>
  <button
    v-tip="bare && `${action.label} ${game.title}`"
    :class="[!bare && 'btn', !bare && action.look, { fill: percent }]"
    :style="{ '--done': `${percent}%` }"
    :disabled="!action.run || (action.download && !online)"
    :aria-label="`${action.label} ${game.title}`"
    @click="action.run?.()"
  >
    <component :is="action.icon" :class="{ spin: !action.run }" :size="action.run ? 13 : 15" :fill="solid ? 'currentColor' : 'none'" />
    <template v-if="!bare">{{ action.label }}{{ percent ? ` (${percent}%)` : '' }}</template>
  </button>
</template>

<style scoped>
.fill {
  background: linear-gradient(90deg, color-mix(in srgb, var(--load) 45%, var(--raised)) var(--done), var(--raised) var(--done));
}
</style>

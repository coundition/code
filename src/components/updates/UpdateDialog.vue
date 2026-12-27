<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useLibrary } from '../../composables/useLibrary'
import { useUpdater } from '../../composables/useUpdater'
import { bytes } from '../../lib/format'
import BaseButton from '../ui/BaseButton.vue'
import LoadingText from '../ui/LoadingText.vue'
import ModalShell from '../ui/ModalShell.vue'
import ProgressBar from '../ui/ProgressBar.vue'
import UpdateNotes from './UpdateNotes.vue'

const { version, kind, phase, offer, progress, percent, problem, open, playing, download, install } = useUpdater()
const { activeId } = useDownloads()
const { find } = useLibrary()

const installing = computed(() => phase.value === 'installing')
const game = computed(() => playing.value[0] && (find(playing.value[0])?.title ?? 'your game'))
const line = computed(() => {
  if (phase.value === 'failed') return 'The download stopped. Check your connection and try again.'
  if (problem.value) return `Couldn't install it: ${problem.value}`
  if (game.value) return `Close ${game.value} to install the update.`
  const steps = kind.value === 'package' ? "You'll enter your password, then Coundition restarts." : 'Coundition restarts to finish the update.'
  return activeId.value ? `${steps} Your game download pauses, and you can resume it afterwards.` : steps
})

function hide() {
  if (!installing.value) open.value = false
}
</script>

<template>
  <ModalShell v-if="open && offer" title="Update Coundition" @close="hide">
    <template #header>
      <header>
        <h2>Coundition {{ offer.version }} is here</h2>
        <p>You have {{ version }}.</p>
      </header>
    </template>
    <UpdateNotes :notes="offer.notes" />
    <div v-if="phase === 'downloading'" class="download">
      <ProgressBar :percent="percent" />
      <p><span>Downloading</span><span v-if="progress.total">{{ bytes(progress.received) }} of {{ bytes(progress.total) }}</span></p>
    </div>
    <p v-else-if="installing"><LoadingText>Installing the update</LoadingText></p>
    <p v-else class="line" :class="{ bad: problem || phase === 'failed' }">{{ line }}</p>
    <template #footer>
      <BaseButton :disabled="installing" @click="hide">{{ phase === 'downloading' ? 'Hide' : 'Later' }}</BaseButton>
      <BaseButton v-if="phase === 'failed'" look="main" @click="download">Try again</BaseButton>
      <BaseButton v-else look="main" :disabled="phase !== 'ready' || !!game" @click="install">Update and restart</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
header p,
.download p,
.line {
  color: var(--dim);
}

.download {
  display: grid;
  gap: 8px;
}

.download p {
  display: flex;
  justify-content: space-between;
  font-variant-numeric: tabular-nums;
}

.line {
  overflow-wrap: anywhere;
}

.bad {
  color: var(--bad);
}
</style>

<script setup lang="ts">
import { computed } from 'vue'
import { useQuit } from '../../composables/useQuit'
import ModalShell from '../ui/ModalShell.vue'

const { obstacle, names, quit } = useQuit()
const several = computed(() => names.value.length > 1)
const who = computed(() => new Intl.ListFormat('en').format(names.value))

function stopAndQuit() {
  obstacle.value = null
  quit(true)
}
</script>

<template>
  <ModalShell v-if="obstacle === 'game'" :title="several ? 'Close your games first' : 'Close the game first'" @close="obstacle = null">
    <p>{{ who }} {{ several ? 'are' : 'is' }} still running. Close {{ several ? 'them' : 'it' }}, then quit Coundition.</p>
    <template #footer>
      <button class="btn main" @click="obstacle = null">OK</button>
    </template>
  </ModalShell>
  <ModalShell v-else-if="obstacle === 'download'" title="Quit while downloading?" @close="obstacle = null">
    <p>{{ several ? `${names.length} downloads aren't` : `${who} isn't` }} finished. You can resume {{ several ? 'them' : 'it' }} the next time you open Coundition.</p>
    <template #footer>
      <button class="btn" @click="obstacle = null">Keep downloading</button>
      <button class="btn danger" @click="stopAndQuit">Quit</button>
    </template>
  </ModalShell>
</template>

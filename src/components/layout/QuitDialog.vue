<script setup lang="ts">
import { computed } from 'vue'
import { useQuit } from '../../composables/useQuit'
import BaseButton from '../ui/BaseButton.vue'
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
      <BaseButton look="main" @click="obstacle = null">OK</BaseButton>
    </template>
  </ModalShell>
  <ModalShell v-else-if="obstacle === 'download'" title="Quit while downloading?" @close="obstacle = null">
    <p>{{ several ? `${names.length} downloads aren't` : `${who} isn't` }} finished. You can resume {{ several ? 'them' : 'it' }} the next time you open Coundition.</p>
    <template #footer>
      <BaseButton @click="obstacle = null">Keep downloading</BaseButton>
      <BaseButton look="danger" @click="stopAndQuit">Quit</BaseButton>
    </template>
  </ModalShell>
</template>

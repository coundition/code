<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Game, Leftovers } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()

const { downloads, cancel, discard } = useDownloads()
const { fail } = useNotice()
const found = ref<Leftovers | null>(null)

function stop(how: (id: string) => void) {
  how(props.game.id)
  emit('close')
}

watch(() => downloads.value[props.game.id], (download) => download || emit('close'))
onMounted(async () => (found.value = await backend.leftovers(props.game.id).catch(fail) ?? null))
</script>

<template>
  <ModalShell :title="`Stop downloading ${game.title}?`" @close="emit('close')">
    <p v-if="found">{{ bytes(found.size) }} is already on your disk. Keep it to pick up where you left off, or delete it to free up the space.</p>
    <p v-else>You can install it again from your library.</p>
    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton v-if="found" look="danger" @click="stop(discard)">Delete files</BaseButton>
      <BaseButton look="main" @click="stop(cancel)">{{ found ? 'Keep files' : 'Stop' }}</BaseButton>
    </template>
  </ModalShell>
</template>

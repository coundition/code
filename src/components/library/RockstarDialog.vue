<script setup lang="ts">
import { useGameActions } from '../../composables/useGameActions'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()
const { openRockstar } = useGameActions()

function open() {
  openRockstar(props.game)
  emit('close')
}
</script>

<template>
  <ModalShell title="Don't buy this game again" @close="emit('close')">
    <p>The Rockstar Games Launcher may show BUY NOW, but you already own {{ game.title }} on {{ storeNames[game.store] }}. Use the launcher to change settings, and start the game with Play in Coundition.</p>
    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton look="main" @click="open">Open launcher</BaseButton>
    </template>
  </ModalShell>
</template>

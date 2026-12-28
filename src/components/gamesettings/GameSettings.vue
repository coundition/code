<script setup lang="ts">
import { computed } from 'vue'
import { Gamepad2, HardDrive, SlidersHorizontal } from '@lucide/vue'
import type { Game } from '../../types/game'
import SettingsShell from '../settings/SettingsShell.vue'
import GameFiles from './GameFiles.vue'
import GameGeneral from './GameGeneral.vue'
import GamePlaying from './GamePlaying.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()

const groups = computed(() => [
  {
    pages: [
      { label: 'General', icon: SlidersHorizontal, page: GameGeneral },
      { label: 'Playing', icon: Gamepad2, page: GamePlaying },
      ...(props.game.installed ? [{ label: 'Files', icon: HardDrive, page: GameFiles }] : []),
    ],
  },
])
</script>

<template>
  <SettingsShell :title="game.title" :groups="groups" :game="game" ready @close="emit('close')" />
</template>

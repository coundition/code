<script setup lang="ts">
import { computed } from 'vue'
import { HardDrive, Save, SlidersHorizontal, Wrench } from '@lucide/vue'
import type { Game } from '../../types/game'
import SettingsShell from '../settings/SettingsShell.vue'
import GameCompatibility from './GameCompatibility.vue'
import GameFiles from './GameFiles.vue'
import GameGeneral from './GameGeneral.vue'
import GameSaves from './GameSaves.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()

const groups = computed(() => [
  {
    pages: [
      { label: 'General', icon: SlidersHorizontal, page: GameGeneral },
      { label: 'Compatibility', icon: Wrench, page: GameCompatibility },
      { label: 'Saves', icon: Save, page: GameSaves },
      ...(props.game.installed ? [{ label: 'Files', icon: HardDrive, page: GameFiles }] : []),
    ],
  },
])
</script>

<template>
  <SettingsShell :title="game.title" :groups="groups" :game="game" ready @close="emit('close')" />
</template>

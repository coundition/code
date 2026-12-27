<script setup lang="ts">
import { X } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import type { Game } from '../../types/game'

defineProps<{ game: Game }>()
const { leaving, cancel } = useDownloads()
</script>

<template>
  <button v-tip class="btn icon" :aria-label="`Stop downloading ${game.title}`" :disabled="!!leaving[game.id]" @click="cancel(game.id)">
    <X :size="15" />
  </button>
</template>

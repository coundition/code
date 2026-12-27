<script setup lang="ts">
import { X } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import type { Game } from '../../types/game'
import IconButton from '../ui/IconButton.vue'

defineProps<{ game: Game }>()
const { leaving, cancel } = useDownloads()
</script>

<template>
  <IconButton look="filled" :label="`Stop downloading ${game.title}`" :icon="X" :size="15" :disabled="!!leaving[game.id]" @click="cancel(game.id)" />
</template>

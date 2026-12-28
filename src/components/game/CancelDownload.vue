<script setup lang="ts">
import { X } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useStopDownload } from '../../composables/useStopDownload'
import type { Game } from '../../types/game'
import IconButton from '../ui/IconButton.vue'

defineProps<{ game: Game }>()
const { leaving } = useDownloads()
const { askStop } = useStopDownload()
</script>

<template>
  <IconButton look="filled" :label="`Stop downloading ${game.title}`" :icon="X" :size="15" :disabled="!!leaving[game.id]" @click="askStop(game)" />
</template>

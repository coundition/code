<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useNetwork } from '../../composables/useNetwork'
import { sized } from '../../lib/format'
import type { Game } from '../../types/game'

const props = defineProps<{ game: Game; small?: boolean }>()
const { downloads, percentOf } = useDownloads()
const { online } = useNetwork()
const broken = ref(false)

watch([() => props.game.cover, online], () => (broken.value = false))

const missing = computed(() => (downloads.value[props.game.id] && !props.small ? 100 - percentOf(props.game.id) : null))
</script>

<template>
  <span class="cover" :class="{ small }">
    <img v-if="game.cover && !broken" :src="sized(game.cover, small ? 96 : 360)" alt="" loading="lazy" draggable="false" @error="broken = true" />
    <span v-else-if="!small" class="name">{{ game.title }}</span>
    <span v-if="missing !== null" class="missing" :style="{ height: `${missing}%` }" />
  </span>
</template>

<style scoped>
.cover {
  position: relative;
  display: block;
  overflow: hidden;
  aspect-ratio: 3 / 4;
  border-radius: var(--small);
  background: var(--raised);
}

.small {
  flex: none;
  width: 33px;
  border-radius: var(--small);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.name {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  padding: 12px;
  color: var(--dim);
  text-align: center;
}

.missing {
  position: absolute;
  inset: 0 0 auto;
  background: color-mix(in srgb, var(--bg) 65%, transparent);
  backdrop-filter: grayscale(1);
}
</style>

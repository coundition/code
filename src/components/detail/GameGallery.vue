<script setup lang="ts">
import { computed, ref } from 'vue'
import { Play } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'
import { backend } from '../../lib/backend'
import type { About } from '../../types/game'

const props = defineProps<{ about: About; title: string }>()
const { fail } = useNotice()
const at = ref(0)
const picture = computed(() => props.about.pictures[at.value])

function step(by: number) {
  const count = props.about.pictures.length
  if (count) at.value = (at.value + by + count) % count
}
</script>

<template>
  <div class="gallery" @keydown.left.prevent="step(-1)" @keydown.right.prevent="step(1)">
    <div v-if="picture" class="large">
      <img :key="picture.large" :src="picture.large" :alt="`${title}, picture ${at + 1} of ${about.pictures.length}`" draggable="false" />
    </div>
    <div class="small">
      <button
        v-for="video in about.videos"
        :key="video.id"
        :aria-label="`Watch ${video.name ?? 'the trailer'} in your browser`"
        :title="`${video.name ?? 'Trailer'} (opens in your browser)`"
        @click="backend.openVideo(video.id).catch(fail)"
      >
        <img :src="`https://i.ytimg.com/vi/${video.id}/mqdefault.jpg`" alt="" loading="lazy" draggable="false" />
        <span><Play :size="16" fill="currentColor" /></span>
      </button>
      <button
        v-for="(item, index) in about.pictures"
        :key="item.small"
        :aria-label="`Show picture ${index + 1}`"
        :aria-current="index === at || undefined"
        @click="at = index"
      >
        <img :src="item.small" alt="" loading="lazy" draggable="false" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.gallery {
  display: grid;
  gap: 8px;
}

.large {
  overflow: hidden;
  aspect-ratio: 16 / 9;
  border-radius: 6px;
  background: var(--bg);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.large img {
  object-fit: contain;
}

.small {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 6px;
}

button {
  position: relative;
  overflow: hidden;
  aspect-ratio: 16 / 9;
  padding: 0;
  border-radius: 4px;
  background: var(--raised);
}

button img {
  opacity: 0.6;
}

button:hover img,
button[aria-current] img {
  opacity: 1;
}

button:active img {
  opacity: 0.45;
}

button[aria-current] {
  box-shadow: 0 0 0 2px var(--fg);
}

span {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
}
</style>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronLeft, ChevronRight, Play } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { videoPicture } from '../../composables/usePictures'
import { backend } from '../../lib/backend'
import type { About } from '../../types/game'

const props = defineProps<{ about: About; title: string }>()
const { fail } = useNotice()
const { online } = useNetwork()
const at = ref(0)
const video = ref<{ id: string; page: string } | null>(null)
const picture = computed(() => props.about.pictures[at.value])

async function watchVideo(id: string) {
  try {
    video.value = { id, page: await backend.videoPage(id) }
  } catch (error) {
    fail(error)
  }
}

function show(index: number) {
  video.value = null
  at.value = index
}

watch(online, (value) => {
  if (!value) video.value = null
})

function step(by: number) {
  const count = props.about.pictures.length
  if (count) show((at.value + by + count) % count)
}
</script>

<template>
  <div class="gallery" @keydown.left.prevent="step(-1)" @keydown.right.prevent="step(1)">
    <div v-if="video" class="large">
      <iframe :key="video.id" :src="video.page" :title="`${title}, video`" allow="autoplay; encrypted-media; fullscreen" allowfullscreen />
    </div>
    <div v-else-if="picture" class="large" :style="{ backgroundImage: `url('${picture.small}')` }">
      <img :key="picture.large" :src="picture.large" :alt="`${title}, picture ${at + 1} of ${about.pictures.length}`" draggable="false" />
      <template v-if="about.pictures.length > 1">
        <button v-tip class="turn" aria-label="Previous picture" @click="step(-1)"><ChevronLeft :size="20" /></button>
        <button v-tip class="turn next" aria-label="Next picture" @click="step(1)"><ChevronRight :size="20" /></button>
      </template>
    </div>
    <div class="small">
      <button
        v-for="item in about.videos"
        :key="item.id"
        :aria-label="`Play ${item.name ?? 'the trailer'}`"
        v-tip="item.name ?? 'Trailer'"
        :title="online ? undefined : 'Videos need an internet connection'"
        :aria-current="item.id === video?.id || undefined"
        :disabled="!online"
        @click="watchVideo(item.id)"
      >
        <img :src="videoPicture(item.id)" alt="" draggable="false" />
        <span><Play :size="16" fill="currentColor" /></span>
      </button>
      <button
        v-for="(item, index) in about.pictures"
        :key="item.small"
        :aria-label="`Show picture ${index + 1}`"
        :aria-current="(!video && index === at) || undefined"
        @click="show(index)"
      >
        <img :src="item.small" alt="" draggable="false" />
      </button>
    </div>
    <button v-if="video" class="btn" @click="backend.openVideo(video.id).catch(fail)">Open on YouTube</button>
  </div>
</template>

<style scoped>
.gallery {
  display: grid;
  gap: 8px;
}

.large {
  position: relative;
  overflow: hidden;
  aspect-ratio: 16 / 9;
  border-radius: var(--round);
  background: var(--bg) center / contain no-repeat;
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

.turn {
  position: absolute;
  top: calc(50% - 18px);
  left: 10px;
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  padding: 0;
  border-radius: 50%;
  background: color-mix(in srgb, var(--bg) 70%, transparent);
}

.turn:hover {
  background: var(--raised-hover);
}

.turn:active {
  background: var(--raised-press);
}

.next {
  right: 10px;
  left: auto;
}

.small {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 8px;
}

iframe {
  display: block;
  width: 100%;
  height: 100%;
  border: 0;
}

.small button {
  position: relative;
  overflow: hidden;
  aspect-ratio: 16 / 9;
  padding: 0;
  border-radius: var(--small);
  background: var(--raised);
}

.small button img {
  opacity: 0.6;
}

.small button:enabled:hover img,
.small button[aria-current] img {
  opacity: 1;
}

.small button:enabled:active img {
  opacity: 0.45;
}

button[aria-current] {
  box-shadow: 0 0 0 2px var(--fg);
}


.btn {
  justify-self: start;
}

span {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
}
</style>

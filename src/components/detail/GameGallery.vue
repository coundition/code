<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronLeft, ChevronRight, Play } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { videoPicture } from '../../composables/usePictures'
import { backend } from '../../lib/backend'
import type { About } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import IconButton from '../ui/IconButton.vue'
import PressArea from '../ui/PressArea.vue'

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
        <IconButton class="turn" look="cover" label="Previous picture" :icon="ChevronLeft" :size="20" @click="step(-1)" />
        <IconButton class="turn next" look="cover" label="Next picture" :icon="ChevronRight" :size="20" @click="step(1)" />
      </template>
    </div>
    <div class="small">
      <PressArea
        v-for="item in about.videos"
        class="thumb"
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
      </PressArea>
      <PressArea
        v-for="(item, index) in about.pictures"
        class="thumb"
        :key="item.small"
        :aria-label="`Show picture ${index + 1}`"
        :aria-current="(!video && index === at) || undefined"
        @click="show(index)"
      >
        <img :src="item.small" alt="" draggable="false" />
      </PressArea>
    </div>
    <BaseButton v-if="video" class="open" @click="backend.openVideo(video.id).catch(fail)">Open on YouTube</BaseButton>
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

.thumb {
  position: relative;
  overflow: hidden;
  aspect-ratio: 16 / 9;
  padding: 0;
  border-radius: var(--small);
  background: var(--raised);
}

.thumb img {
  opacity: 0.6;
}

.thumb:enabled:hover img,
.thumb[aria-current] img {
  opacity: 1;
}

.thumb:enabled:active img {
  opacity: 0.45;
}

.thumb[aria-current] {
  box-shadow: 0 0 0 2px var(--fg);
}

span {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
}

.open {
  justify-self: start;
}
</style>

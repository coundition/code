<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronRight, PanelRightClose } from '@lucide/vue'
import { useAbout } from '../../composables/useAbout'
import { useNetwork } from '../../composables/useNetwork'
import { usePictures } from '../../composables/usePictures'
import { useReports } from '../../composables/useReports'
import { useView } from '../../composables/useView'
import { sized } from '../../lib/format'
import type { Game } from '../../types/game'
import WindowControls from '../layout/WindowControls.vue'
import StoreNames from '../library/StoreNames.vue'
import IconButton from '../ui/IconButton.vue'
import TextButton from '../ui/TextButton.vue'
import GameActions from './GameActions.vue'
import GameSummary from './GameSummary.vue'

const LOAD_DELAY = 250

const props = defineProps<{ game: Game }>()
const { select, dialog } = useView()
const { about, load } = useAbout()
const { load: loadReports } = useReports()
const { preload, stop } = usePictures()
const { online } = useNetwork()
const broken = ref(false)
const art = computed(() => (broken.value ? null : (props.game.hero ?? props.game.cover)))
const summary = computed(() => {
  const text = about.value[props.game.id]?.summary ?? props.game.description
  return text === props.game.title ? null : text
})

watch(
  [() => props.game.id, online] as const,
  ([id], _, onCleanup) => {
    broken.value = false
    let current = true
    const timer = setTimeout(async () => {
      loadReports(id).catch(() => {})
      await load(id).catch(() => {})
      const found = about.value[id]
      if (current && found && online.value) preload(found)
    }, LOAD_DELAY)
    onCleanup(() => {
      current = false
      clearTimeout(timer)
      stop()
    })
  },
  { immediate: true },
)
</script>

<template>
  <aside :aria-label="game.title">
    <header data-tauri-drag-region>
      <IconButton label="Close details" :icon="PanelRightClose" @click="select(null)" />
      <WindowControls />
    </header>
    <div class="art">
      <img v-if="art" :key="art" :src="sized(art, 640)" alt="" draggable="false" @error="broken = true" />
    </div>
    <div class="body">
      <div>
        <h2><TextButton class="title" aria-haspopup="dialog" @click="dialog = 'about'">{{ game.title }}<ChevronRight :size="15" /></TextButton></h2>
        <StoreNames class="store" :game="game" />
      </div>
      <GameActions :game="game" />
      <GameSummary :game="game" />
      <p v-if="summary">{{ summary }}</p>
    </div>
  </aside>
</template>

<style scoped>
aside {
  flex: none;
  overflow-y: auto;
  width: 316px;
  background: var(--side);
}

header {
  position: sticky;
  top: 0;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 52px;
  padding: 0 10px;
  background: var(--side);
}

.art {
  overflow: hidden;
  aspect-ratio: 16 / 9;
  margin: 0 16px;
  border-radius: var(--round);
  background: var(--raised);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.title {
  display: flex;
  align-items: center;
  gap: 4px;
  white-space: normal;
}

.title svg {
  flex: none;
  color: var(--dim);
}

.title:hover svg {
  color: var(--fg);
}

.store {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
  color: var(--dim);
}

.body {
  display: grid;
  gap: 16px;
  padding: 16px;
}

p {
  display: -webkit-box;
  overflow: hidden;
  color: var(--dim);
  line-height: 1.5;
  overflow-wrap: anywhere;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 6;
}

@media (max-width: 1000px) {
  aside {
    width: 264px;
  }
}
</style>

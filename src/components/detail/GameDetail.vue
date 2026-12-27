<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ChevronRight, PanelRightClose } from '@lucide/vue'
import { useAbout } from '../../composables/useAbout'
import { useNetwork } from '../../composables/useNetwork'
import { usePictures } from '../../composables/usePictures'
import { useView } from '../../composables/useView'
import { sized } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import WindowControls from '../layout/WindowControls.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import GameActions from './GameActions.vue'
import GameFacts from './GameFacts.vue'

const LOAD_DELAY = 250

const props = defineProps<{ game: Game }>()
const { select, dialog } = useView()
const { about, load } = useAbout()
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
      <button v-tip aria-label="Close details" @click="select(null)"><PanelRightClose :size="16" /></button>
      <WindowControls />
    </header>
    <div class="art">
      <img v-if="art" :key="art" :src="sized(art, 640)" alt="" draggable="false" @error="broken = true" />
    </div>
    <div class="body">
      <div>
        <h2><button aria-haspopup="dialog" v-tip="'More about this game'" @click="dialog = 'about'">{{ game.title }}<ChevronRight :size="15" /></button></h2>
        <span class="store"><StoreIcon :store="game.store" :size="13" /> {{ storeNames[game.store] }}</span>
      </div>
      <GameActions :game="game" />
      <GameFacts :game="game" />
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

header > button {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: 5px;
  color: var(--dim);
}

header > button:hover {
  background: var(--on);
  color: var(--fg);
}

header > button:active {
  background: var(--press);
}

.art {
  overflow: hidden;
  aspect-ratio: 16 / 9;
  margin: 0 16px;
  border-radius: 6px;
  background: var(--raised);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

h2 button {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 0;
  font-weight: inherit;
  text-align: left;
}

h2 svg {
  flex: none;
  color: var(--dim);
}

h2 button:hover svg {
  color: var(--fg);
}

h2 button:hover {
  text-decoration: underline;
}

h2 button:active {
  color: var(--dim);
}

.store {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 4px;
  color: var(--dim);
}

.body {
  display: grid;
  gap: 14px;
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

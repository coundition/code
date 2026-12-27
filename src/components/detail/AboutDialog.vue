<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { X } from '@lucide/vue'
import { useAbout } from '../../composables/useAbout'
import { useNetwork } from '../../composables/useNetwork'
import { storeNames } from '../../lib/stores'
import type { Block, Game } from '../../types/game'
import Cover from '../library/Cover.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import LoadingText from '../ui/LoadingText.vue'
import ModalShell from '../ui/ModalShell.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import GameActions from './GameActions.vue'
import GameFacts from './GameFacts.vue'
import GameGallery from './GameGallery.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()
const { about, load } = useAbout()
const { online } = useNetwork()
const problem = ref<string | null>(null)
const info = computed(() => about.value[props.game.id])

const text = computed<Block[]>(() => {
  if (info.value?.details.length) return info.value.details
  const short = info.value?.summary ?? props.game.description
  return short && short !== props.game.title ? [{ kind: 'text', text: short }] : []
})

function get() {
  problem.value = null
  load(props.game.id).catch((error) => (problem.value = String(error)))
}

watch(online, () => info.value === undefined && get(), { immediate: true })
</script>

<template>
  <ModalShell wide :title="game.title" @close="emit('close')">
    <template #header>
      <header>
        <Cover small :game="game" />
        <div>
          <h2>{{ game.title }}</h2>
          <span><StoreIcon :store="game.store" :size="13" /> {{ storeNames[game.store] }}</span>
        </div>
        <button v-tip aria-label="Close" @click="emit('close')"><X :size="16" /></button>
      </header>
    </template>
    <div class="body">
      <div class="main">
        <GameGallery v-if="info && (info.pictures.length || info.videos.length)" :about="info" :title="game.title" />
        <p v-if="info === undefined && !problem" class="note"><LoaderMark /> <LoadingText>Loading</LoadingText></p>
        <p v-if="problem && !online" class="note">You're offline. Pictures and the full description will load once you're back online.</p>
        <div v-else-if="problem" class="note">{{ problem }} <button class="btn" @click="get">Try again</button></div>
        <article v-if="text.length">
          <component :is="block.kind === 'heading' ? 'h3' : 'p'" v-for="(block, index) in text" :key="index" :class="block.kind">{{ block.text }}</component>
        </article>
        <p v-else-if="info === null" class="note">No description for this game.</p>
      </div>
      <aside>
        <GameActions plain :game="game" />
        <GameFacts full :game="game" />
      </aside>
    </div>
  </ModalShell>
</template>

<style scoped>
header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 14px 14px 20px;
}

header > div {
  flex: 1;
  min-width: 0;
}

h2 {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

header span {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 2px;
  color: var(--dim);
}

header .cover {
  display: block;
  margin: 0;
}

header > button {
  display: grid;
  flex: none;
  place-items: center;
  align-self: flex-start;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: var(--round);
  color: var(--dim);
}

header > button:hover {
  background: var(--on);
  color: var(--fg);
}

header > button:active {
  background: var(--press);
}

.body {
  display: grid;
  align-content: start;
  grid-template-columns: minmax(0, 1fr) 280px;
  gap: 24px;
  overflow-y: auto;
  padding: 4px 20px 24px;
}

.main,
aside {
  display: grid;
  align-content: start;
  gap: 16px;
}

aside {
  position: sticky;
  top: 0;
  align-self: start;
}

article {
  display: grid;
  gap: 8px;
  max-width: 70ch;
  line-height: 1.6;
  overflow-wrap: anywhere;
  user-select: text;
  cursor: text;
}

h3 {
  margin: 8px 0 0;
  font-size: 13px;
  font-weight: 600;
}

article p {
  color: var(--fg);
}

.item {
  display: list-item;
  margin-left: 18px;
  list-style: disc;
}

.note {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--dim);
}
</style>

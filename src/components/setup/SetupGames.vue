<script setup lang="ts">
import { computed } from 'vue'
import { useFaces } from '../../composables/useFaces'
import type { Layout } from '../../composables/useLook'
import { useSupport } from '../../composables/useSupport'
import { inOrder } from '../../lib/order'
import Cover from '../library/Cover.vue'

const PLACES = 64

defineProps<{ layout: Layout }>()
const { visible } = useSupport()
const { isFace } = useFaces()
const games = computed(() => inOrder(visible.value.filter(isFace), true))
</script>

<template>
  <div class="games" :class="layout">
    <div v-for="place in PLACES" :key="place" class="place">
      <Transition name="game">
        <span v-if="games[place - 1]" class="game">
          <Cover :game="games[place - 1]" :small="layout === 'table'" />
          <template v-if="layout === 'table'">{{ games[place - 1].title }}</template>
        </span>
      </Transition>
    </div>
  </div>
</template>

<style scoped>
.games {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 12px;
  padding: 24px;
}

.place {
  border-radius: var(--round);
  background: var(--raised);
}

.covers {
  grid-template-columns: repeat(auto-fill, minmax(max(104px, 8vw), 1fr));
}

.covers .place {
  aspect-ratio: 3 / 4;
}

.covers .place :deep(.cover) {
  border-radius: inherit;
}

.game {
  border-radius: inherit;
}

.table .place {
  height: 32px;
}

.table .game {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 100%;
  padding: 0 8px;
}

.table .game :deep(.cover) {
  width: 18px;
}

.game-enter-active {
  transition: opacity 240ms ease-out;
}

.game-enter-from {
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .game-enter-active {
    transition: none;
  }
}
</style>

<script setup lang="ts">
import type { Game } from '../../types/game'
import type { Layout } from '../../composables/useLook'

defineProps<{ games: Game[]; layout: Layout }>()
</script>

<template>
  <div :class="layout" aria-hidden="true">
    <template v-if="layout === 'covers'">
      <i v-for="game in games.slice(0, 5)" :key="game.id"><img v-if="game.cover" :src="game.cover" alt="" /></i>
    </template>
    <template v-else>
      <p v-for="game in games.slice(0, 3)" :key="game.id"><i><img v-if="game.cover" :src="game.cover" alt="" /></i><span>{{ game.title }}</span></p>
    </template>
  </div>
</template>

<style scoped>
div {
  display: grid;
  width: 100%;
  max-width: 264px;
  height: 84px;
}

.covers {
  grid-template-columns: repeat(5, minmax(0, 48px));
  align-content: center;
  justify-content: center;
  gap: 4px;
}

.table {
  gap: 4px;
}

i {
  display: block;
  overflow: hidden;
  border-radius: var(--small);
  background: var(--raised-hover);
}

.covers i {
  height: 64px;
}

.table i {
  flex: none;
  width: 19px;
  height: 25px;
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

p {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

span {
  overflow: hidden;
  font-size: 12px;
  font-weight: 400;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>

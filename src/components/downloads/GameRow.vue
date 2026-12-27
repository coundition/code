<script setup lang="ts">
import { useView } from '../../composables/useView'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import Cover from '../library/Cover.vue'

defineProps<{ game: Game; note: string }>()
const { showGame } = useView()
</script>

<template>
  <div class="row" @contextmenu.prevent="openGameMenu(game, $event)">
    <Cover small :game="game" />
    <div>
      <button v-tip.cut="game.title" @click="showGame(game)">{{ game.title }}</button>
      <p>{{ note }}</p>
    </div>
    <slot />
  </div>
</template>

<style scoped>
.row {
  height: 60px;
}

.row > div {
  flex: 1;
  min-width: 0;
  margin-left: 6px;
}

.row > div > button {
  display: block;
  overflow: hidden;
  max-width: 100%;
  padding: 0;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row > div > button:hover {
  text-decoration: underline;
}

.row > div > button:active,
p {
  color: var(--dim);
}

p {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
</style>

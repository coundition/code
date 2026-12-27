<script setup lang="ts">
import { useView } from '../../composables/useView'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import Cover from '../library/Cover.vue'
import TextButton from '../ui/TextButton.vue'

defineProps<{ game: Game; note: string }>()
const { showGame } = useView()
</script>

<template>
  <div class="row" @contextmenu.prevent="openGameMenu(game, $event)">
    <Cover small :game="game" />
    <div>
      <TextButton class="title" v-tip.cut="game.title" @click="showGame(game)">{{ game.title }}</TextButton>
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

p {
  color: var(--dim);
}

p {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.title {
  font-weight: 500;
}
</style>

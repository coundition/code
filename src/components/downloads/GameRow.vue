<script setup lang="ts">
import { useCopies } from '../../composables/useCopies'
import { useView } from '../../composables/useView'
import { openGameMenu } from '../../lib/menus'
import type { Game } from '../../types/game'
import Cover from '../library/Cover.vue'
import StoreNames from '../library/StoreNames.vue'
import TextButton from '../ui/TextButton.vue'

defineProps<{ game: Game; note: string }>()
const { copiesOf } = useCopies()
const { showGame } = useView()
</script>

<template>
  <div class="row" @contextmenu.prevent="openGameMenu(game, $event)">
    <Cover small :game="game" />
    <div>
      <TextButton class="title" v-tip.cut="game.title" @click="showGame(game)">{{ game.title }}</TextButton>
      <p><StoreNames v-if="copiesOf(game).length > 1" class="store" :game="game" />{{ note }}</p>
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

p .store {
  vertical-align: top;
  display: inline-flex;
  margin-right: 12px;
}

.title {
  font-weight: 500;
}
</style>

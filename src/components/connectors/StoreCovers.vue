<script setup lang="ts">
import { computed } from 'vue'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import type { Connectable } from '../../types/game'
import Cover from '../library/Cover.vue'
import PressArea from '../ui/PressArea.vue'

const MOST = 16

const props = defineProps<{ store: Connectable; still?: boolean }>()
const { visible } = useSupport()
const { showGame } = useView()

const first = computed(() =>
  visible.value
    .filter((game) => game.store === props.store)
    .sort((a, b) => (b.played?.last ?? 0) - (a.played?.last ?? 0) || Number(!!b.installed) - Number(!!a.installed) || a.title.localeCompare(b.title))
    .slice(0, MOST),
)
</script>

<template>
  <div v-if="first.length" class="covers">
    <PressArea v-for="game in first" :key="game.id" v-tip class="game" tabindex="-1" :disabled="still" :aria-label="game.title" @click="showGame(game)"><Cover :game="game" /></PressArea>
  </div>
</template>

<style scoped>
.covers {
  display: grid;
  flex: 100 1 160px;
  grid-template-rows: auto;
  grid-template-columns: repeat(auto-fill, 78px);
  grid-auto-rows: 0;
  column-gap: 8px;
  overflow: hidden;
  min-width: 0;
}

.game {
  display: block;
  overflow: hidden;
  min-width: 0;
}

.game:enabled:hover {
  opacity: 0.85;
}

.game:enabled:active {
  opacity: 0.7;
}
</style>

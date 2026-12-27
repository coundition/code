<script setup lang="ts">
import { computed } from 'vue'
import { useLibrary } from '../../composables/useLibrary'
import { useView, type Layout } from '../../composables/useView'
import Cover from '../library/Cover.vue'

const GAMES = 8

const { games } = useLibrary()
const { layout } = useView()
const shown = computed(() => games.value.filter((game) => game.cover).slice(0, GAMES))
const layouts: { value: Layout; label: string }[] = [
  { value: 'covers', label: 'Covers' },
  { value: 'table', label: 'List' },
]
</script>

<template>
  <div class="layouts" role="group" aria-label="Show games as">
    <button v-for="{ value, label } in layouts" :key="value" :aria-pressed="layout === value" @click="layout = value">
      <span class="picture" :class="value" aria-hidden="true">
        <i v-for="index in value === 'covers' ? GAMES : 4" :key="index"><Cover v-if="shown[index - 1]" small :game="shown[index - 1]" /></i>
      </span>
      {{ label }}
    </button>
  </div>
</template>

<style scoped>
.layouts {
  display: flex;
  gap: 4px;
}

button {
  display: grid;
  gap: 6px;
  padding: 8px 8px 6px;
  border-radius: 7px;
  color: var(--dim);
  text-align: left;
}

button:hover {
  background: var(--hover);
  color: var(--fg);
}

button:active {
  background: var(--press);
}

button[aria-pressed='true'] {
  background: var(--on);
  color: var(--fg);
}

.picture {
  display: grid;
  gap: 4px;
  width: 116px;
  height: 78px;
}

.picture.covers {
  grid-template-columns: repeat(4, 1fr);
}

i {
  position: relative;
  border-radius: 2px;
  background: #3d3d42;
}

.picture.table i {
  width: 12px;
}

.picture.table i::after {
  position: absolute;
  top: calc(50% - 2px);
  left: 18px;
  width: 70px;
  height: 4px;
  border-radius: 2px;
  background: #5a5a60;
  content: '';
}

.picture.table i:nth-child(even)::after {
  width: 48px;
}

.layouts .cover {
  width: 100%;
  height: 100%;
  border-radius: 2px;
  aspect-ratio: auto;
}
</style>

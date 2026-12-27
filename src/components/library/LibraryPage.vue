<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { useLibrary } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { useView } from '../../composables/useView'
import { openGameMenu } from '../../lib/menus'
import GameCard from './GameCard.vue'
import GameTable from './GameTable.vue'

const { games, refreshing, problem } = useLibrary()
const { place, search, filters, clearFilters, shown, layout, coverSize, refreshList, selected, select, activate } = useView()
const { online } = useNetwork()
const wall = ref<HTMLElement>()

async function move(event: KeyboardEvent) {
  const columns = getComputedStyle(wall.value!).gridTemplateColumns.split(' ').length
  const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -columns, ArrowDown: columns }[event.key]
  if (!step) return
  event.preventDefault()
  const next = shown.value[shown.value.findIndex((game) => game.id === selected.value?.id) + step]
  if (!next) return
  select(next)
  await nextTick()
  wall.value?.querySelector<HTMLElement>('[aria-pressed=true]')?.focus()
}
</script>

<template>
  <div class="page">
    <div v-if="!shown.length" class="empty">
      <template v-if="filters.length">
        <p>{{ search ? `No game matches "${search}" with these filters.` : 'No game matches these filters.' }}</p>
        <button class="btn" @click="clearFilters">Clear filters</button>
      </template>
      <p v-else-if="search">No game matches "{{ search }}".</p>
      <p v-else-if="games.length && place === 'updates'">Every installed game is up to date.</p>
      <p v-else-if="games.length">Nothing is installed yet. Pick a game from All games to install it.</p>
      <p v-else-if="refreshing.length">Getting your games. A large library can take a minute the first time.</p>
      <template v-else>
        <p>{{ problem || 'No games yet. Get a game in one of your connected stores, then refresh.' }}</p>
        <button v-if="online" class="btn" @click="refreshList">{{ problem ? 'Try again' : 'Refresh' }}</button>
      </template>
    </div>
    <GameTable v-else-if="layout === 'table'" />
    <div v-else ref="wall" class="wall" :class="coverSize" @keydown="move">
      <GameCard
        v-for="game in shown"
        :key="game.id"
        :game="game"
        :selected="selected?.id === game.id"
        @click="select(game)"
        @dblclick="activate(game)"
        @keydown.enter.prevent="activate(game)"
        @contextmenu.prevent="openGameMenu(game, $event)"
      />
    </div>
  </div>
</template>

<style scoped>
.page {
  flex: 1;
  min-height: 0;
  overflow-y: scroll;
  padding: 4px 2px 20px 12px;
}

.wall {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 8px 4px;
}

.wall.small {
  grid-template-columns: repeat(auto-fill, minmax(116px, 1fr));
}

.wall.large {
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
}

.empty {
  display: grid;
  justify-items: start;
  gap: 12px;
  padding: 8px;
  color: var(--dim);
}
</style>

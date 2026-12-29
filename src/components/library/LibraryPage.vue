<script setup lang="ts">
import { nextTick, ref } from 'vue'
import { useLibrary } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { usePlace } from '../../composables/usePlace'
import { openListMenu } from '../../lib/listMenus'
import { openGameMenu } from '../../lib/menus'
import BaseButton from '../ui/BaseButton.vue'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import LoadingText from '../ui/LoadingText.vue'
import GameCard from './GameCard.vue'
import GameTable from './GameTable.vue'

const { games, refreshing, problem } = useLibrary()
const { scope, scopes, search, filters, clearFilters, place, open, collection, hidesHere, shown, hidesMatches, layout, coverSize, refreshList, selected, select, activate } = useView()
const { showing, toggle } = useSupport()
const { online } = useNetwork()
const { current } = usePlace()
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
  <div v-if="games.length && showing !== 'only' && place !== 'hidden' && !current" class="scope"><ChoiceGroup v-model="scope" tabs label="Which games to show" :choices="scopes" /></div>
  <div class="page" @contextmenu.prevent="openListMenu">
    <div v-if="!shown.length" class="empty">
      <template v-if="hidesMatches">
        <p>{{ search ? `The games that match "${search}" aren't supported.` : "These games aren't supported." }}</p>
        <BaseButton @click="toggle">Show them</BaseButton>
      </template>
      <template v-else-if="filters.length">
        <p>{{ search ? `No game matches "${search}" with these filters.` : 'No game matches these filters.' }}</p>
        <BaseButton @click="clearFilters">Clear filters</BaseButton>
      </template>
      <p v-else-if="search">No game matches "{{ search }}".</p>
      <p v-else-if="collection && scope === 'all' && !hidesHere">No games in this collection yet. Right-click a game and choose Collections to add it.</p>
      <template v-else-if="hidesHere && scope === 'all'">
        <p>The games here are hidden.</p>
        <BaseButton @click="open('hidden')">Show them</BaseButton>
      </template>
      <template v-else-if="games.length">
        <p>Nothing installed yet.</p>
        <BaseButton @click="scope = 'all'">Show all games</BaseButton>
      </template>
      <p v-else-if="refreshing.length" class="loading"><LoaderMark /> <LoadingText>Loading your games. A big library can take a minute the first time.</LoadingText></p>
      <template v-else>
        <p>{{ problem || 'No games yet. If you just got one, refresh.' }}</p>
        <BaseButton v-if="online" @click="refreshList">{{ problem ? 'Try again' : 'Refresh' }}</BaseButton>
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
        @contextmenu.prevent.stop="openGameMenu(game, $event)"
      />
    </div>
  </div>
</template>

<style scoped>
.scope {
  display: flex;
  flex: none;
  padding: 0 20px 8px;
}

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

.loading {
  display: flex;
  align-items: center;
  gap: 8px;
}

.empty {
  display: grid;
  justify-items: start;
  gap: 12px;
  padding: 8px;
  color: var(--dim);
}
</style>

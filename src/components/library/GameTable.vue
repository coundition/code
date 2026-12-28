<script setup lang="ts">
import { Star } from '@lucide/vue'
import { usePersonal } from '../../composables/usePersonal'
import { statusOf } from '../../composables/useStatus'
import { useView } from '../../composables/useView'
import { bytes } from '../../lib/format'
import { openGameMenu } from '../../lib/menus'
import Cover from './Cover.vue'
import StoreNames from './StoreNames.vue'

const { shown, selected, select, activate } = useView()
const { isFavourite } = usePersonal()

function move(event: KeyboardEvent, step: number) {
  const row = (event.currentTarget as HTMLElement)[step > 0 ? 'nextElementSibling' : 'previousElementSibling']
  if (row instanceof HTMLElement) row.focus()
}
</script>

<template>
  <table>
    <thead>
      <tr>
        <th>Name</th>
        <th>Store</th>
        <th>Status</th>
        <th class="number">Size</th>
      </tr>
    </thead>
    <tbody>
      <tr
        v-for="game in shown"
        :key="game.id"
        tabindex="0"
        :class="{ on: selected?.id === game.id }"
        :aria-selected="selected?.id === game.id"
        @focus="select(game)"
        @click="select(game)"
        @dblclick="activate(game)"
        @keydown.enter.prevent="activate(game)"
        @keydown.down.prevent="move($event, 1)"
        @keydown.up.prevent="move($event, -1)"
        @contextmenu.prevent.stop="openGameMenu(game, $event)"
      >
        <td v-tip.cut="game.title"><span class="cell"><Cover small :game="game" /> {{ game.title }}<Star v-if="isFavourite(game)" class="star" :size="13" fill="currentColor" role="img" aria-label="Favourite" :aria-hidden="false" /></span></td>
        <td><StoreNames :game="game" fit /></td>
        <td :class="{ live: game.installed }">{{ statusOf(game) === 'Not installed' ? '' : statusOf(game) }}</td>
        <td class="number">{{ game.installed ? bytes(game.installed.size) : '' }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
table {
  width: 100%;
  border-collapse: collapse;
  table-layout: fixed;
}

th {
  color: var(--dim);
  font-weight: 500;
  text-align: left;
}

th:first-child {
  width: 46%;
}

th:last-child {
  width: 90px;
}

th,
td {
  overflow: hidden;
  height: 44px;
  padding: 0 8px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

td {
  color: var(--dim);
}

td:first-child {
  color: var(--fg);
  font-weight: 500;
}

tbody tr:hover {
  background: var(--hover);
}

tbody tr:active {
  background: var(--press);
}

tbody tr.on {
  background: var(--on);
}

.cell {
  display: flex;
  align-items: center;
  gap: 8px;
}

.star {
  flex: none;
}

.cell :deep(.cover) {
  width: 24px;
}

th {
  position: sticky;
  top: -4px;
  z-index: 1;
  height: 32px;
  background: var(--bg);
}

.live {
  color: var(--live);
}

.number {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
</style>

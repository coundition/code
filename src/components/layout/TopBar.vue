<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownUp, LayoutGrid, List, Search, X } from '@lucide/vue'
import { useView } from '../../composables/useView'
import { openSortMenu, sortNames } from '../../lib/menus'
import { storeNames } from '../../lib/stores'
import OfflineBadge from './OfflineBadge.vue'
import WindowControls from './WindowControls.vue'

const { place, isList, search, sort, layout, selected, shown } = useView()
const titles = { all: 'All games', installed: 'Installed', updates: 'Updates', downloads: 'Downloads', connectors: 'Connectors', settings: 'Settings', ...storeNames }
const title = computed(() => titles[place.value])
</script>

<template>
  <header data-tauri-drag-region>
    <h1>{{ title }} <small v-if="isList">{{ shown.length }}</small></h1>
    <OfflineBadge />
    <label v-if="isList" class="find" for="search">
      <Search :size="14" />
      <input id="search" v-model="search" placeholder="Search" aria-label="Search games" @keydown.esc="search = ''" />
      <button v-if="search" aria-label="Clear search" @click="search = ''"><X :size="13" /></button>
    </label>
    <template v-if="isList">
      <button class="sort" aria-haspopup="menu" :aria-label="`Sort by: ${sortNames[sort]}`" @click="openSortMenu">
        <ArrowDownUp :size="14" /> <span>{{ sortNames[sort] }}</span>
      </button>
      <div class="views">
        <button aria-label="Covers" :aria-pressed="layout === 'covers'" @click="layout = 'covers'"><LayoutGrid :size="15" /></button>
        <button aria-label="List" :aria-pressed="layout === 'table'" @click="layout = 'table'"><List :size="16" /></button>
      </div>
    </template>
    <WindowControls v-if="!selected || !isList" />
  </header>
</template>

<style scoped>
header {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
  height: 52px;
  padding: 0 12px 0 20px;
  container-type: inline-size;
}

h1 small {
  margin-left: 4px;
  color: var(--dim);
  font-size: 13px;
  font-weight: 400;
}

h1 {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  pointer-events: none;
}

.find {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 0 1 220px;
  min-width: 90px;
  height: 32px;
  padding: 0 10px;
  border-radius: 5px;
  background: var(--side);
  color: var(--dim);
  cursor: text !important;
}

.find:hover {
  background: var(--raised);
}

.find:focus-within {
  box-shadow: 0 0 0 2px #77777e;
}

input {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: 0;
  outline: 0;
  background: none;
  color: var(--fg);
}

input::placeholder {
  color: inherit;
}

.find button {
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  margin-right: -4px;
  padding: 0;
  border-radius: 4px;
}

.find button:hover {
  background: var(--on);
  color: var(--fg);
}

.find button:active {
  background: var(--press);
}

.sort {
  display: flex;
  flex: none;
  align-items: center;
  gap: 7px;
  height: 32px;
  padding: 0 10px;
  border-radius: 5px;
  white-space: nowrap;
}

.sort svg {
  color: var(--dim);
}

.views {
  display: flex;
}

.views button {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: 5px;
  color: var(--dim);
}

.sort:hover,
.views button:hover {
  background: var(--hover);
}

.sort:active,
.views button:active {
  background: var(--press);
}

.views [aria-pressed='true'] {
  background: var(--on);
  color: var(--fg);
}

@container (max-width: 460px) {
  .find ~ .sort span,
  h1:has(~ .find) {
    display: none;
  }

  .find {
    flex: 1;
  }
}
</style>

<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw, Search, X } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import LoaderMark from '../ui/LoaderMark.vue'
import ListTools from './ListTools.vue'
import OfflineBadge from './OfflineBadge.vue'
import WindowControls from './WindowControls.vue'

const { place, isList, search, listRefreshing, refreshList, selected, shown } = useView()
const { online } = useNetwork()
const titles = { all: 'All games', installed: 'Installed', updates: 'Updates', downloads: 'Downloads', connectors: 'Connectors', settings: 'Settings', ...storeNames }
const title = computed(() => titles[place.value])
const refreshLabel = computed(() => (place.value in storeNames ? `Refresh ${title.value}` : 'Refresh all stores'))
</script>

<template>
  <header data-tauri-drag-region>
    <h1>{{ title }} <small v-if="isList">{{ shown.length }}</small></h1>
    <button v-if="isList && online" v-tip="`${refreshLabel} (Ctrl+R)`" class="refresh" :aria-label="refreshLabel" :disabled="listRefreshing" @click="refreshList">
      <LoaderMark v-if="listRefreshing" :size="14" />
      <RefreshCw v-else :size="14" />
    </button>
    <OfflineBadge />
    <label v-if="isList" class="find" for="search">
      <Search :size="14" />
      <input id="search" v-model="search" placeholder="Search" aria-label="Search games" @keydown.esc="search = ''" />
      <button v-if="search" v-tip aria-label="Clear search" @click="search = ''"><X :size="13" /></button>
    </label>
    <ListTools v-if="isList" />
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
  min-width: 80px;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--round);
  background: var(--side);
  color: var(--dim);
  cursor: text !important;
}

.find:hover {
  background: var(--raised);
}

.find:focus-within {
  box-shadow: 0 0 0 2px var(--faint);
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
  border-radius: var(--small);
}

.find button:hover {
  background: var(--on);
  color: var(--fg);
}

.find button:active {
  background: var(--press);
}

.refresh {
  display: grid;
  flex: none;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: var(--round);
  color: var(--dim);
}

.refresh:enabled:hover {
  background: var(--hover);
  color: var(--fg);
}

.refresh:enabled:active {
  background: var(--press);
}

@container (max-width: 460px) {
  h1:has(~ .find) {
    display: none;
  }

  .find {
    flex: 1;
  }
}
</style>

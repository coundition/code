<script setup lang="ts">
import { computed } from 'vue'
import { RefreshCw, Search, X } from '@lucide/vue'
import { useLibrary } from '../../composables/useLibrary'
import { useNetwork } from '../../composables/useNetwork'
import { usePlace } from '../../composables/usePlace'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { storeNames } from '../../lib/stores'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import IconButton from '../ui/IconButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import ListTools from './ListTools.vue'
import OfflineBadge from './OfflineBadge.vue'
import WindowControls from './WindowControls.vue'

const { games } = useLibrary()
const { current } = usePlace()
const { place, scope, scopes, collection, isList, search, listRefreshing, refreshList, selected, shown } = useView()
const { showing } = useSupport()
const { online } = useNetwork()
const titles: Record<string, string> = { all: 'Library', downloads: 'Downloads', connectors: 'Connectors', hidden: 'Hidden', ...storeNames }
const title = computed(() => collection.value?.name ?? titles[place.value])
const refreshLabel = computed(() => (place.value in storeNames ? `Refresh ${title.value}` : 'Refresh all stores'))
</script>

<template>
  <header :class="{ store: current }" data-tauri-drag-region>
    <div v-if="current && games.length && showing !== 'only'" class="scope"><ChoiceGroup v-model="scope" tabs label="Which games to show" :choices="scopes" /></div>
    <h1 v-else>{{ showing === 'only' ? 'Unsupported' : title }} <small v-if="isList && showing === 'only'">{{ shown.length }}</small></h1>
    <IconButton
      v-if="isList && online"
      :label="refreshLabel"
      :tip="`${refreshLabel} (Ctrl+R)`"
      :icon="listRefreshing ? LoaderMark : RefreshCw"
      :size="14"
      :disabled="listRefreshing"
      @click="refreshList"
    />
    <OfflineBadge />
    <label v-if="isList" class="find" for="search">
      <Search :size="14" />
      <input id="search" v-model="search" placeholder="Search" aria-label="Search games" @keydown.esc="search = ''" />
      <IconButton v-if="search" class="clear" small label="Clear search" :icon="X" :size="13" @click="search = ''" />
    </label>
    <ListTools v-if="isList" />
    <WindowControls v-if="!current && (!selected || !isList)" />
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

.store {
  flex-wrap: wrap;
  height: auto;
  min-height: 52px;
  padding-block: 10px;
}

.scope {
  display: flex;
  margin-right: auto;
}

.store .find {
  flex: 1 1 80px;
  max-width: 220px;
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

.clear {
  margin-right: -6px;
}

@container (max-width: 460px) {
  h1:has(~ .find) {
    display: none;
  }

  .find {
    flex: 1;
  }
}

@container (max-width: 560px) {
  .scope {
    flex-basis: 100%;
    order: 1;
  }

  .store .find {
    max-width: none;
  }
}
</style>

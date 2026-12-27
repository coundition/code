<script setup lang="ts">
import { ArrowDownWideNarrow, ArrowUpNarrowWide, Funnel, LayoutGrid, List, Proportions } from '@lucide/vue'
import { useView } from '../../composables/useView'
import { directionNames, openCoverMenu, openFilterMenu, openSortMenu, sortNames } from '../../lib/menus'

const { filters, sort, reversed, layout } = useView()
</script>

<template>
  <div class="tools">
    <button aria-haspopup="menu" title="Filter" :aria-label="filters.length ? `Filter, ${filters.length} on` : 'Filter'" :class="{ on: filters.length }" @click="openFilterMenu">
      <Funnel :size="14" /> <span>Filter</span> <small v-if="filters.length">{{ filters.length }}</small>
    </button>
    <button aria-haspopup="menu" title="Sort" :aria-label="`Sort by: ${sortNames[sort]}, ${directionNames[sort][reversed ? 1 : 0]}`" @click="openSortMenu">
      <component :is="reversed ? ArrowUpNarrowWide : ArrowDownWideNarrow" :size="15" /> <span>{{ sortNames[sort] }}</span>
    </button>
    <button v-if="layout === 'covers'" class="icon" aria-haspopup="menu" title="Cover size" aria-label="Cover size" @click="openCoverMenu"><Proportions :size="15" /></button>
    <button class="icon" title="Covers" aria-label="Covers" :aria-pressed="layout === 'covers'" @click="layout = 'covers'"><LayoutGrid :size="15" /></button>
    <button class="icon" title="List" aria-label="List" :aria-pressed="layout === 'table'" @click="layout = 'table'"><List :size="16" /></button>
  </div>
</template>

<style scoped>
.tools {
  display: flex;
  flex: none;
  gap: 2px;
}

button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  height: 32px;
  padding: 0 10px;
  border-radius: 5px;
  white-space: nowrap;
}

.icon {
  width: 32px;
  padding: 0;
}

svg {
  flex: none;
  color: var(--dim);
}

small {
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

button:hover {
  background: var(--hover);
}

button:active {
  background: var(--press);
}

.on,
[aria-pressed='true'] {
  background: var(--on);
}

.on svg,
[aria-pressed='true'] svg {
  color: var(--fg);
}

@container (max-width: 620px) {
  button {
    width: 32px;
    padding: 0;
  }

  span,
  small {
    display: none;
  }
}
</style>

<script setup lang="ts">
import { ArrowDownWideNarrow, ArrowUpNarrowWide, Eye, EyeOff, Funnel, LayoutGrid, List, Proportions } from '@lucide/vue'
import { useView } from '../../composables/useView'
import { directionNames, openCoverMenu, openFilterMenu, openSortMenu, sortNames } from '../../lib/listMenus'
import BaseButton from '../ui/BaseButton.vue'
import IconButton from '../ui/IconButton.vue'

const { filters, sort, reversed, layout, unsupported, showUnsupported } = useView()
</script>

<template>
  <div class="tools">
    <BaseButton
      v-if="unsupported.length"
      v-tip
      look="quiet"
      class="tool long"
      :icon="showUnsupported ? Eye : EyeOff"
      :aria-label="`${showUnsupported ? 'Hide' : 'Show'} games not supported on Linux, ${unsupported.length}`"
      :aria-current="showUnsupported || undefined"
      @click="showUnsupported = !showUnsupported"
    >
      <span>Unsupported</span> <small>{{ unsupported.length }}</small>
    </BaseButton>
    <BaseButton
      v-tip
      look="quiet"
      class="tool"
      :icon="Funnel"
      aria-haspopup="menu"
      :aria-label="filters.length ? `Filter, ${filters.length} on` : 'Filter'"
      :aria-current="!!filters.length || undefined"
      @click="openFilterMenu"
    >
      <span>Filter</span> <small v-if="filters.length">{{ filters.length }}</small>
    </BaseButton>
    <BaseButton
      v-tip
      look="quiet"
      class="tool"
      :icon="reversed ? ArrowUpNarrowWide : ArrowDownWideNarrow"
      aria-haspopup="menu"
      :aria-label="`Sort by: ${sortNames[sort]}, ${directionNames[sort][reversed ? 1 : 0]}`"
      @click="openSortMenu"
    >
      <span>{{ sortNames[sort] }}</span>
    </BaseButton>
    <IconButton v-if="layout === 'covers'" label="Cover size" :icon="Proportions" :size="15" aria-haspopup="menu" @click="openCoverMenu" />
    <IconButton label="Covers" :icon="LayoutGrid" :size="15" :aria-pressed="layout === 'covers'" @click="layout = 'covers'" />
    <IconButton label="List" :icon="List" :aria-pressed="layout === 'table'" @click="layout = 'table'" />
  </div>
</template>

<style scoped>
.tools {
  display: flex;
  flex: none;
  gap: 2px;
}

.tool {
  padding: 0 10px;
}

span {
  color: var(--fg);
}

small {
  font-size: 12px;
}

@container (max-width: 780px) {
  .long {
    width: 32px;
    padding: 0;
  }

  .long span,
  .long small {
    display: none;
  }
}

@container (max-width: 620px) {
  .tool {
    width: 32px;
    padding: 0;
  }

  span,
  small {
    display: none;
  }
}
</style>

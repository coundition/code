<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownToLine, CircleArrowUp, HardDrive, LayoutGrid, Plug, Settings } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useLibrary } from '../../composables/useLibrary'
import { useSettings } from '../../composables/useSettings'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import LoaderMark from '../ui/LoaderMark.vue'
import LogoMark from '../ui/LogoMark.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import DownloadStatus from './DownloadStatus.vue'
import SideItem from './SideItem.vue'
import UpdateItem from '../updates/UpdateItem.vue'

const { downloads } = useDownloads()
const { installed, updates, refreshing } = useLibrary()
const { open: settingsOpen } = useSettings()
const { visible } = useSupport()
const { place, open, stores } = useView()

const places = computed(() => [
  { id: 'all' as const, label: 'All games', icon: LayoutGrid, count: visible.value.length },
  { id: 'installed' as const, label: 'Installed', icon: HardDrive, count: installed.value.length },
  { id: 'updates' as const, label: 'Updates', icon: CircleArrowUp, count: updates.value.length },
  { id: 'downloads' as const, label: 'Downloads', icon: ArrowDownToLine, count: Object.keys(downloads.value).length },
])
</script>

<template>
  <aside>
    <div class="brand" data-tauri-drag-region><LogoMark /> <strong>Coundition</strong></div>
    <nav aria-label="Library">
      <SideItem v-for="item in places" :key="item.id" :label="item.label" :icon="item.icon" :count="item.count" :current="place === item.id" @click="open(item.id)" />
    </nav>
    <nav aria-label="Stores">
      <h2>Stores</h2>
      <SideItem v-for="store in stores" :key="store.id" :label="store.name" :count="store.count" :current="place === store.id" @click="open(store.id)">
        <template #icon><StoreIcon :store="store.id" /></template>
        <template v-if="refreshing.includes(store.id)" #end><LoaderMark :size="13" role="img" aria-label="Refreshing" :aria-hidden="false" /></template>
      </SideItem>
      <SideItem label="Connectors" :icon="Plug" :current="place === 'connectors'" @click="place = 'connectors'" />
    </nav>
    <div class="bottom">
      <DownloadStatus />
      <UpdateItem />
      <SideItem label="Settings" :icon="Settings" :current="settingsOpen" @click="settingsOpen = true" />
    </div>
  </aside>
</template>

<style scoped>
aside {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 24px;
  width: 208px;
  padding: 0 8px 8px;
  background: var(--side);
}

.brand {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 52px;
  margin-bottom: -20px;
  padding: 0 10px;
}

.brand > * {
  pointer-events: none;
}

.brand svg {
  width: 22px;
}

strong {
  font-weight: 600;
}

nav {
  display: grid;
  gap: 2px;
}

h2 {
  padding: 0 10px 6px;
  color: var(--dim);
  font-size: 12px;
  font-weight: 500;
}

.bottom {
  display: grid;
  gap: 8px;
  margin-top: auto;
}
</style>

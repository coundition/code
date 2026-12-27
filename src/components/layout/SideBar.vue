<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownToLine, CircleArrowUp, HardDrive, LayoutGrid, Plug, Settings } from '@lucide/vue'
import { useDownloads } from '../../composables/useDownloads'
import { useLibrary } from '../../composables/useLibrary'
import { useView } from '../../composables/useView'
import LoaderMark from '../ui/LoaderMark.vue'
import LogoMark from '../ui/LogoMark.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import DownloadStatus from './DownloadStatus.vue'

const { downloads } = useDownloads()
const { games, installed, updates, refreshing } = useLibrary()
const { place, stores } = useView()

const places = computed(() => [
  { id: 'all' as const, label: 'All games', icon: LayoutGrid, count: games.value.length },
  { id: 'installed' as const, label: 'Installed', icon: HardDrive, count: installed.value.length || '' },
  { id: 'updates' as const, label: 'Updates', icon: CircleArrowUp, count: updates.value.length || '' },
  { id: 'downloads' as const, label: 'Downloads', icon: ArrowDownToLine, count: Object.keys(downloads.value).length || '' },
])
</script>

<template>
  <aside>
    <div class="brand" data-tauri-drag-region><LogoMark /> <strong>Coundition</strong></div>
    <nav aria-label="Library">
      <button v-for="item in places" :key="item.id" :aria-current="place === item.id ? 'page' : undefined" @click="place = item.id">
        <component :is="item.icon" :size="15" />
        <span>{{ item.label }}</span>
        <small>{{ item.count }}</small>
      </button>
    </nav>
    <nav aria-label="Stores">
      <h2>Stores</h2>
      <button v-for="store in stores" :key="store.id" :aria-current="place === store.id ? 'page' : undefined" @click="place = store.id">
        <StoreIcon :store="store.id" />
        <span>{{ store.name }}</span>
        <LoaderMark v-if="refreshing.includes(store.id)" :size="13" role="img" aria-label="Refreshing" :aria-hidden="false" />
        <small v-else>{{ store.count }}</small>
      </button>
      <button :aria-current="place === 'connectors' ? 'page' : undefined" @click="place = 'connectors'">
        <Plug :size="15" />
        <span>Connectors</span>
      </button>
    </nav>
    <div class="bottom">
      <DownloadStatus />
      <button :aria-current="place === 'settings' ? 'page' : undefined" @click="place = 'settings'">
        <Settings :size="15" />
        <span>Settings</span>
      </button>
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

button {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 32px;
  padding: 0 10px;
  border-radius: var(--round);
  text-align: left;
}

button:hover {
  background: var(--hover);
}

button:active {
  background: var(--press);
}

[aria-current] {
  background: var(--on) !important;
}

svg {
  flex: none;
  color: var(--dim);
}

.brand svg,
[aria-current] svg {
  color: var(--fg);
}

span {
  flex: 1;
  min-width: 0;
}

small {
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

.bottom {
  display: grid;
  gap: 8px;
  margin-top: auto;
}
</style>

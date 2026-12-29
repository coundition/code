<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownToLine, EyeOff, Layers, Library, Plug, Settings } from '@lucide/vue'
import { useCollections } from '../../composables/useCollections'
import { useDownloadCount } from '../../composables/useDownloadCount'
import { useFaces } from '../../composables/useFaces'
import { useLibrary } from '../../composables/useLibrary'
import { usePlace } from '../../composables/usePlace'
import { useSettings } from '../../composables/useSettings'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { openCollectionMenu } from '../../lib/personalMenus'
import { storeNames } from '../../lib/stores'
import StoreSide from '../shop/StoreSide.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import LogoMark from '../ui/LogoMark.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import DownloadStatus from './DownloadStatus.vue'
import SideItem from './SideItem.vue'
import UpdateItem from '../updates/UpdateItem.vue'

const { downloadCount } = useDownloadCount()
const { refreshing } = useLibrary()
const { open: settingsOpen } = useSettings()
const { visible } = useSupport()
const { inside, enter } = usePlace()
const { place, open, stores } = useView()
const { collections, isIn } = useCollections()
const { isFace, hidden } = useFaces()

const faces = computed(() => visible.value.filter(isFace))

const places = computed(() => [
  { id: 'all' as const, label: 'Library', icon: Library, count: faces.value.length },
  { id: 'downloads' as const, label: 'Downloads', icon: ArrowDownToLine, count: downloadCount.value },
])
</script>

<template>
  <aside>
    <div v-if="inside" class="brand store" data-tauri-drag-region><StoreIcon :store="inside" /> <strong>{{ storeNames[inside] }}</strong></div>
    <div v-else class="brand" data-tauri-drag-region><LogoMark /> <strong>Coundition</strong></div>
    <StoreSide v-if="inside" :store="inside" />
    <template v-else>
      <nav aria-label="Library">
        <SideItem v-for="item in places" :key="item.id" :label="item.label" :icon="item.icon" :count="item.count" :current="place === item.id" @click="open(item.id)" />
      </nav>
      <nav aria-label="Stores">
        <h2>Stores</h2>
        <SideItem v-for="store in stores" :key="store.id" :label="store.name" :count="store.count" :current="place === store.id" @click="enter(store.id)">
          <template #icon><StoreIcon :store="store.id" /></template>
          <template v-if="refreshing.includes(store.id)" #end><LoaderMark :size="13" role="img" aria-label="Refreshing" :aria-hidden="false" /></template>
        </SideItem>
        <SideItem label="Connectors" :icon="Plug" :current="place === 'connectors'" @click="place = 'connectors'" />
      </nav>
      <nav v-if="collections.length || hidden.length" class="collections" aria-label="Collections">
        <h2>Collections</h2>
        <SideItem
          v-for="collection in collections"
          :key="collection.id"
          :label="collection.name"
          :icon="Layers"
          :count="faces.filter((game) => isIn(collection, game)).length"
          :current="place === `in:${collection.id}`"
          @click="open(`in:${collection.id}`)"
          @contextmenu.prevent="openCollectionMenu(collection, $event)"
        />
        <SideItem v-if="hidden.length" label="Hidden" :icon="EyeOff" :count="hidden.length" :current="place === 'hidden'" @click="open('hidden')" />
      </nav>
    </template>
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
  flex: none;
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
  font: 700 16px/1 var(--logo);
}

.store strong {
  font: 600 15px/1 system-ui, sans-serif;
}

aside :deep(nav) {
  display: grid;
  flex: none;
  grid-template-columns: minmax(0, 1fr);
  gap: 2px;
}

.collections {
  flex: 0 1 auto;
  overflow-y: auto;
  min-height: 0;
}

aside :deep(h2) {
  padding: 0 10px 6px;
  color: var(--dim);
  font-size: 12px;
  font-weight: 500;
}

.bottom {
  display: grid;
  flex: none;
  gap: 8px;
  margin-top: auto;
}
</style>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ArrowDownToLine, CircleArrowUp, Gamepad2, HardDrive, Keyboard, LayoutGrid, SlidersHorizontal, X } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import InfoBar from '../layout/InfoBar.vue'
import MenuPopup from '../layout/MenuPopup.vue'
import SideItem from '../layout/SideItem.vue'
import IconButton from '../ui/IconButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import LibrarySettings from './LibrarySettings.vue'
import PlaySettings from './PlaySettings.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'
import UpdateSettings from './UpdateSettings.vue'

const groups = [
  {
    title: 'Coundition',
    pages: [
      { label: 'General', icon: SlidersHorizontal, page: GeneralSettings },
      { label: 'Library', icon: LayoutGrid, page: LibrarySettings },
      { label: 'Shortcuts', icon: Keyboard, page: ShortcutSettings },
      { label: 'Updates', icon: CircleArrowUp, page: UpdateSettings },
    ],
  },
  {
    title: 'Games',
    pages: [
      { label: 'Downloads', icon: ArrowDownToLine, page: DownloadSettings },
      { label: 'Storage', icon: HardDrive, page: StorageSettings },
      { label: 'Playing', icon: Gamepad2, page: PlaySettings },
    ],
  },
]

const { settings, open, load } = useSettings()
const { fail } = useNotice()
const current = ref('General')
const page = computed(() => groups.flatMap((group) => group.pages).find((entry) => entry.label === current.value)!.page)

onMounted(() => load().catch(fail))
</script>

<template>
  <ModalShell class="settings" title="Settings" wide @close="open = false">
    <template #header>
      <aside>
        <h1 data-tauri-drag-region>Settings</h1>
        <nav v-for="group in groups" :key="group.title" :aria-label="group.title">
          <h3>{{ group.title }}</h3>
          <SideItem v-for="{ label, icon } in group.pages" :key="label" :label="label" :icon="icon" :current="current === label" @click="current = label" />
        </nav>
      </aside>
    </template>
    <main>
      <header data-tauri-drag-region>
        <h2>{{ current }}</h2>
        <IconButton label="Close" :icon="X" :size="18" @click="open = false" />
      </header>
      <div v-if="settings" :key="current" class="page"><component :is="page" /></div>
    </main>
    <InfoBar class="notice" />
    <MenuPopup />
  </ModalShell>
</template>

<style scoped>
.settings[open] {
  grid-template: minmax(0, 1fr) / 216px minmax(0, 1fr);
  width: min(1000px, 100vw - 48px);
  height: min(680px, 100vh - 48px);
  overflow: hidden;
  background: var(--bg);
}

aside {
  display: flex;
  flex-direction: column;
  gap: 24px;
  overflow-y: auto;
  padding: 0 8px 16px;
  background: var(--side);
}

h1,
header {
  flex: none;
  height: 64px;
}

h1 {
  margin-bottom: -16px;
  padding: 20px 10px 0;
}

nav {
  display: grid;
  gap: 2px;
}

h3 {
  margin: 0;
  padding: 0 10px 6px;
  color: var(--dim);
  font-size: 12px;
  font-weight: 500;
}

main {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 16px 0 24px;
}

h2 {
  font-size: 20px;
  pointer-events: none;
}

.settings .notice {
  position: absolute;
  bottom: 16px;
  left: 240px;
}

.page {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 24px;
  overflow-y: auto;
  padding: 8px 24px 24px;
}
</style>

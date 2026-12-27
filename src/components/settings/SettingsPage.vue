<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ArrowDownToLine, Gamepad2, HardDrive, Info, Keyboard, SlidersHorizontal } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import AboutSettings from './AboutSettings.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import PlaySettings from './PlaySettings.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'

const groups = [
  { id: 'general', label: 'General', icon: SlidersHorizontal, page: GeneralSettings },
  { id: 'downloads', label: 'Downloads', icon: ArrowDownToLine, page: DownloadSettings },
  { id: 'games', label: 'Games', icon: Gamepad2, page: PlaySettings },
  { id: 'storage', label: 'Storage', icon: HardDrive, page: StorageSettings },
  { id: 'shortcuts', label: 'Shortcuts', icon: Keyboard, page: ShortcutSettings },
  { id: 'about', label: 'About', icon: Info, page: AboutSettings },
]

const { settings, load } = useSettings()
const { fail } = useNotice()
const open = ref('general')
const page = computed(() => groups.find((group) => group.id === open.value)!.page)

onMounted(() => load().catch(fail))
</script>

<template>
  <div class="settings">
    <nav aria-label="Settings">
      <button v-for="group in groups" :key="group.id" :aria-current="open === group.id ? 'page' : undefined" @click="open = group.id">
        <component :is="group.icon" :size="15" /> {{ group.label }}
      </button>
    </nav>
    <div v-if="settings" :key="open" class="page"><component :is="page" /></div>
  </div>
</template>

<style scoped>
.settings {
  display: flex;
  flex: 1;
  gap: 12px;
  min-height: 0;
  padding-left: 12px;
}

nav {
  display: grid;
  flex: none;
  align-content: start;
  gap: 1px;
  width: 160px;
  padding-top: 4px;
}

nav button {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 32px;
  padding: 0 10px;
  border-radius: 5px;
  color: var(--dim);
}

nav button:hover {
  background: var(--hover);
  color: var(--fg);
}

nav button:active {
  background: var(--press);
}

nav [aria-current] {
  background: var(--on);
  color: var(--fg);
}

.page {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 28px;
  min-width: 0;
  overflow-y: scroll;
  padding: 4px 10px 28px 0;
}

.page :deep(h2) {
  margin-bottom: 10px;
}

.page :deep(.card) {
  border-radius: 8px;
  background: var(--side);
}

.page :deep(b) {
  margin-right: 8px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.page :deep(.hint) {
  margin: 10px 16px 0;
  color: var(--dim);
}
</style>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import AboutSettings from './AboutSettings.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import PlaySettings from './PlaySettings.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'

const groups = [
  { label: 'General', page: GeneralSettings },
  { label: 'Downloads', page: DownloadSettings },
  { label: 'Games', page: PlaySettings },
  { label: 'Storage', page: StorageSettings },
  { label: 'Shortcuts', page: ShortcutSettings },
  { label: 'About', page: AboutSettings },
]

const { settings, load } = useSettings()
const { fail } = useNotice()
const open = ref('General')
const page = computed(() => groups.find((group) => group.label === open.value)!.page)

onMounted(() => load().catch(fail))
</script>

<template>
  <nav aria-label="Settings">
    <button v-for="{ label } in groups" :key="label" :aria-current="open === label ? 'page' : undefined" @click="open = label">{{ label }}</button>
  </nav>
  <div v-if="settings" :key="open" class="page">
    <div><component :is="page" /></div>
  </div>
</template>

<style scoped>
nav {
  display: flex;
  flex: none;
  gap: 2px;
  padding: 4px 20px 0 9px;
}

button {
  height: 32px;
  padding: 0 11px;
  border-radius: var(--round);
  color: var(--dim);
}

button:hover {
  background: var(--hover);
  color: var(--fg);
}

button:active {
  background: var(--press);
}

[aria-current] {
  background: var(--on) !important;
  color: var(--fg);
}

.page {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 24px 20px 32px;
}

.page > div {
  display: grid;
  gap: 24px;
  max-width: 640px;
}
</style>

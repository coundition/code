<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import BaseButton from '../ui/BaseButton.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import PlaySettings from './PlaySettings.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'
import UpdateSettings from './UpdateSettings.vue'

const groups = [
  { label: 'General', page: GeneralSettings },
  { label: 'Downloads', page: DownloadSettings },
  { label: 'Games', page: PlaySettings },
  { label: 'Storage', page: StorageSettings },
  { label: 'Shortcuts', page: ShortcutSettings },
  { label: 'Updates', page: UpdateSettings },
]

const { settings, load } = useSettings()
const { fail } = useNotice()
const open = ref('General')
const page = computed(() => groups.find((group) => group.label === open.value)!.page)

onMounted(() => load().catch(fail))
</script>

<template>
  <nav aria-label="Settings">
    <BaseButton v-for="{ label } in groups" :key="label" class="tab" look="quiet" :aria-current="open === label ? 'page' : undefined" @click="open = label">{{ label }}</BaseButton>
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

.tab {
  padding: 0 11px;
}
</style>

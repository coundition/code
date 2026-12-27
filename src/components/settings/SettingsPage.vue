<script setup lang="ts">
import { onMounted } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import AboutSettings from './AboutSettings.vue'
import DownloadSettings from './DownloadSettings.vue'
import GeneralSettings from './GeneralSettings.vue'
import PlaySettings from './PlaySettings.vue'
import ShortcutSettings from './ShortcutSettings.vue'
import StorageSettings from './StorageSettings.vue'

const { settings, load } = useSettings()
const { fail } = useNotice()

onMounted(() => load().catch(fail))
</script>

<template>
  <div v-if="settings" class="page">
    <div>
      <GeneralSettings />
      <PlaySettings />
    </div>
    <div>
      <DownloadSettings />
      <StorageSettings />
      <ShortcutSettings />
      <AboutSettings />
    </div>
  </div>
</template>

<style scoped>
.page {
  display: grid;
  flex: 1;
  grid-template-columns: minmax(0, 1fr);
  align-content: start;
  gap: 40px;
  min-height: 0;
  overflow-y: scroll;
  padding: 8px 20px 40px;
}

.page > div {
  display: grid;
  align-content: start;
  gap: 40px;
}

@media (min-width: 1300px) {
  .page {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Usage } from '../../types/game'
import DiskMeter from '../downloads/DiskMeter.vue'
import LoadingText from '../ui/LoadingText.vue'
import SettingRow from './SettingRow.vue'
import SettingsSection from './SettingsSection.vue'

const { say, fail } = useNotice()
const { settings } = useSettings()
const usage = ref<Usage | null>(null)

const kinds: { title: string; size: keyof Usage; note: string }[] = [
  { title: 'Proton data', size: 'prefixes', note: 'Windows files your games need, sometimes with your saves.' },
  { title: 'Library data', size: 'library', note: 'Your game list, sign-ins, and install records.' },
  { title: 'Logs', size: 'logs', note: 'Handy when a game or a download fails.' },
]

const measure = () => backend.storageUsage().then((found) => (usage.value = found)).catch(fail)

async function deleteLogs() {
  try {
    await backend.deleteLogs()
    say('Logs deleted')
    await measure()
  } catch (error) {
    fail(error)
  }
}

onMounted(measure)
</script>

<template>
  <SettingsSection title="Storage">
    <DiskMeter :key="settings!.install_folder" class="space" />
    <SettingRow v-for="{ title, size, note } in kinds" :key="title" beside :title="title" :note="note">
      <span class="size"><template v-if="usage">{{ bytes(usage[size]) }}</template><LoadingText v-else>Checking</LoadingText></span>
    </SettingRow>
    <div class="actions">
      <button class="btn" @click="backend.openDataFolder().catch(fail)">Open data folder</button>
      <button class="btn" :disabled="!usage?.logs" @click="deleteLogs">Delete logs</button>
    </div>
  </SettingsSection>
</template>

<style scoped>
.space {
  margin: 12px 0 4px;
}

.size {
  width: 64px;
  font-variant-numeric: tabular-nums;
}

.actions {
  display: flex;
  gap: 8px;
}
</style>

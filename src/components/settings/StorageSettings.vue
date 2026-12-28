<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Usage } from '../../types/game'
import DiskMeter from '../downloads/DiskMeter.vue'
import BaseButton from '../ui/BaseButton.vue'
import LoadingText from '../ui/LoadingText.vue'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'

const { say, fail } = useNotice()
const { settings } = useSettings()
const usage = ref<Usage | null>(null)

const kinds: { title: string; size: keyof Usage; note?: string }[] = [
  { title: 'Proton data', size: 'prefixes', note: 'Windows files your games need, sometimes with your saves.' },
  { title: 'Library data', size: 'library' },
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
  <SettingGroup>
    <DiskMeter :key="settings!.install_folder" class="space" />
  </SettingGroup>
  <SettingGroup>
    <SettingRow v-for="{ title, size, note } in kinds" :key="title" :title="title" :note="note">
      <span v-if="usage" class="size">{{ bytes(usage[size]) }}</span><LoadingText v-else>Checking</LoadingText>
    </SettingRow>
    <SettingRow title="Logs">
      <span v-if="usage" class="size">{{ bytes(usage.logs) }}</span><LoadingText v-else>Checking</LoadingText>
      <BaseButton :disabled="!usage?.logs" @click="deleteLogs">Delete</BaseButton>
    </SettingRow>
    <SettingRow title="Data folder"><BaseButton @click="backend.openDataFolder().catch(fail)">Open</BaseButton></SettingRow>
  </SettingGroup>
</template>

<style scoped>
div.space {
  padding: 20px 16px 16px;
}

.space :deep(.meter) {
  background: var(--over);
}

.size {
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}
</style>

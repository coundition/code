<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog'
import { useSettings } from '../../composables/useSettings'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SettingRow from './SettingRow.vue'
import SettingsSection from './SettingsSection.vue'

const { settings, change } = useSettings()
const speeds = [
  { value: 4, label: 'Light' },
  { value: 8, label: 'Balanced' },
  { value: 16, label: 'Full' },
]

async function chooseFolder() {
  const folder = await open({ directory: true, defaultPath: settings.value!.install_folder })
  if (folder) await change({ install_folder: folder })
}
</script>

<template>
  <SettingsSection title="Downloads">
    <SettingRow title="Install folder">
      <span v-tip.cut="settings!.install_folder" class="path">{{ settings!.install_folder }}</span>
      <button class="btn" @click="chooseFolder">Change</button>
    </SettingRow>
    <SettingRow title="Speed" note="Pick Light if downloads slow down everything else on your connection. Applies from the next download.">
      <ChoiceGroup :model-value="settings!.parts_at_once" label="Speed" :choices="speeds" @update:model-value="change({ parts_at_once: $event })" />
    </SettingRow>
  </SettingsSection>
</template>

<style scoped>
.path {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>

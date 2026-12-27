<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog'
import { useSettings } from '../../composables/useSettings'
import DiskMeter from '../downloads/DiskMeter.vue'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'
import SettingRow from './SettingRow.vue'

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
  <section>
    <h2>Location</h2>
    <div class="card">
      <SettingRow title="Install folder" :note="settings!.install_folder">
        <button class="btn" @click="chooseFolder">Change</button>
      </SettingRow>
      <DiskMeter :key="settings!.install_folder" class="space" />
    </div>
  </section>
  <section>
    <h2>Speed</h2>
    <div class="card">
      <SettingRow
        title="Download speed"
        :note="`${settings!.parts_at_once} parts at once. Fewer parts leave more of your connection for other things. Applies from the next download.`"
      >
        <ChoiceGroup :model-value="settings!.parts_at_once" label="Download speed" :choices="speeds" @update:model-value="change({ parts_at_once: $event })" />
      </SettingRow>
      <SettingRow title="Find the fastest server" note="For Epic Games. Tries each server for about a second before a big download. When off, Epic's first server is used.">
        <ToggleSwitch :model-value="settings!.fastest_server" label="Find the fastest server" @update:model-value="change({ fastest_server: $event })" />
      </SettingRow>
    </div>
  </section>
</template>

<style scoped>
.space {
  margin: 0;
  padding: 0 16px 16px;
}
</style>

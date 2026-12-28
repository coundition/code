<script setup lang="ts">
import { Feather, Gauge, Zap } from '@lucide/vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useSettings } from '../../composables/useSettings'
import BaseButton from '../ui/BaseButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import TileButton from '../ui/TileButton.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const speeds = [
  { value: 4, label: 'Light', note: 'Leaves room for everything else', icon: Feather },
  { value: 8, label: 'Balanced', note: 'A bit of both', icon: Gauge },
  { value: 16, label: 'Full', note: 'Fastest', icon: Zap },
]

async function chooseFolder() {
  const folder = await open({ directory: true, defaultPath: settings.value!.install_folder })
  if (folder) await change({ install_folder: folder })
}
</script>

<template>
  <SettingGroup title="Speed for new downloads" tiles>
    <TileButton v-for="{ value, label, note, icon } in speeds" :key="value" :icon="icon" :label="label" :note="note" :chosen="settings!.parts_at_once === value" @click="change({ parts_at_once: value })" />
  </SettingGroup>
  <SettingGroup>
    <SettingRow title="Install folder" :note="settings!.install_folder"><BaseButton @click="chooseFolder">Change</BaseButton></SettingRow>
  </SettingGroup>
</template>

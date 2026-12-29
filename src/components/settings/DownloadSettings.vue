<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import BaseButton from '../ui/BaseButton.vue'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'
import StorageSettings from './StorageSettings.vue'

const { settings, change, chooseFolder } = useSettings()
const speeds = [
  { value: 4, label: 'Light' },
  { value: 8, label: 'Balanced' },
  { value: 16, label: 'Full' },
]
</script>

<template>
  <SettingGroup>
    <SettingRow title="Install folder"><span class="folder">{{ settings!.install_folder }}</span><BaseButton @click="chooseFolder">Change</BaseButton></SettingRow>
    <SettingRow title="Speed" note="Pick Light if downloads slow down everything else on your connection. Applies from the next download.">
      <ChoiceGroup :model-value="settings!.parts_at_once" label="Speed" :choices="speeds" @update:model-value="change({ parts_at_once: $event })" />
    </SettingRow>
  </SettingGroup>
  <StorageSettings />
</template>

<style scoped>
.folder {
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>

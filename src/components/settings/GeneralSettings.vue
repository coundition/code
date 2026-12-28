<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const pages = [
  { value: 'all' as const, label: 'All games' },
  { value: 'installed' as const, label: 'Installed' },
]
</script>

<template>
  <SettingGroup>
    <SettingRow title="Library opens with">
      <ChoiceGroup :model-value="settings!.start_page" label="Library opens with" :choices="pages" @update:model-value="change({ start_page: $event })" />
    </SettingRow>
    <SwitchRow title="Run in the background" note="Closing the window leaves Coundition open. Ctrl+Q quits." :model-value="settings!.keep_running" @update:model-value="change({ keep_running: $event })" />
    <SwitchRow title="Minimize while playing" note="The window comes back when you close the game." :model-value="settings!.minimize_while_playing" @update:model-value="change({ minimize_while_playing: $event })" />
  </SettingGroup>
</template>

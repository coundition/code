<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import { useView, type Sort } from '../../composables/useView'
import { sortNames } from '../../lib/menus'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'
import LayoutPicker from './LayoutPicker.vue'
import SettingRow from './SettingRow.vue'
import SettingsSection from './SettingsSection.vue'

const { settings, change } = useSettings()
const { sort } = useView()

const pages = [
  { value: 'all' as const, label: 'All games' },
  { value: 'installed' as const, label: 'Installed' },
]
const sorts = (Object.keys(sortNames) as Sort[]).map((value) => ({ value, label: sortNames[value] }))
</script>

<template>
  <SettingsSection title="Library">
    <SettingRow title="Show games as"><LayoutPicker /></SettingRow>
    <SettingRow title="Sort by"><SelectButton v-model="sort" label="Sort by" :choices="sorts" /></SettingRow>
    <SettingRow title="First page">
      <ChoiceGroup :model-value="settings!.start_page" label="First page" :choices="pages" @update:model-value="change({ start_page: $event })" />
    </SettingRow>
  </SettingsSection>
  <SettingsSection title="Window">
    <SettingRow beside title="Run in the background" note="Closing the window leaves Coundition open. Ctrl+Q quits.">
      <ToggleSwitch :model-value="settings!.keep_running" label="Run in the background" @update:model-value="change({ keep_running: $event })" />
    </SettingRow>
    <SettingRow beside title="Minimize while playing" note="The window comes back when you close the game.">
      <ToggleSwitch
        :model-value="settings!.minimize_while_playing"
        label="Minimize while playing"
        @update:model-value="change({ minimize_while_playing: $event })"
      />
    </SettingRow>
  </SettingsSection>
</template>

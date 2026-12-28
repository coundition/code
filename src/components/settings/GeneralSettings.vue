<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import { useView, type Sort } from '../../composables/useView'
import { sortNames } from '../../lib/listMenus'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SwitchRow from '../ui/SwitchRow.vue'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const { layout, sort } = useView()

const pages = [
  { value: 'all' as const, label: 'All games' },
  { value: 'installed' as const, label: 'Installed' },
]
const layouts = [
  { value: 'covers' as const, label: 'Covers' },
  { value: 'table' as const, label: 'List' },
]
const sorts = (Object.keys(sortNames) as Sort[]).map((value) => ({ value, label: sortNames[value] }))
</script>

<template>
  <SettingGroup title="Library">
    <SettingRow title="Show games as"><ChoiceGroup v-model="layout" label="Show games as" :choices="layouts" /></SettingRow>
    <SettingRow title="Sort by"><SelectButton v-model="sort" label="Sort by" :choices="sorts" /></SettingRow>
    <SettingRow title="First page">
      <ChoiceGroup :model-value="settings!.start_page" label="First page" :choices="pages" @update:model-value="change({ start_page: $event })" />
    </SettingRow>
  </SettingGroup>
  <SettingGroup title="Window">
    <SwitchRow title="Run in the background" note="Closing the window leaves Coundition open. Ctrl+Q quits." :model-value="settings!.keep_running" @update:model-value="change({ keep_running: $event })" />
    <SwitchRow title="Minimize while playing" :model-value="settings!.minimize_while_playing" @update:model-value="change({ minimize_while_playing: $event })" />
  </SettingGroup>
</template>

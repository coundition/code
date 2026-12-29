<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import { useSupport } from '../../composables/useSupport'
import type { CoverSize, Sort } from '../../composables/useLook'
import { useView } from '../../composables/useView'
import { sortNames } from '../../lib/listMenus'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'
import TileButton from '../ui/TileButton.vue'
import LayoutPreview from './LayoutPreview.vue'
import PlaySettings from './PlaySettings.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const { layout, coverSize, sort } = useView()
const { visible } = useSupport()
const sizes: { value: CoverSize; label: string }[] = [
  { value: 'small', label: 'Small' },
  { value: 'medium', label: 'Medium' },
  { value: 'large', label: 'Large' },
]
const sorts = (Object.keys(sortNames) as Sort[]).map((value) => ({ value, label: sortNames[value] }))
const pages = [
  { value: 'all' as const, label: 'All games' },
  { value: 'installed' as const, label: 'Installed' },
]
</script>

<template>
  <SettingGroup>
    <SettingRow title="Show games as">
      <TileButton label="Covers" :chosen="layout === 'covers'" @click="layout = 'covers'"><LayoutPreview :games="visible" layout="covers" /></TileButton>
      <TileButton label="List" :chosen="layout === 'table'" @click="layout = 'table'"><LayoutPreview :games="visible" layout="table" /></TileButton>
    </SettingRow>
    <SettingRow v-if="layout === 'covers'" title="Cover size"><ChoiceGroup v-model="coverSize" label="Cover size" :choices="sizes" /></SettingRow>
    <SettingRow title="Sort by"><SelectButton v-model="sort" label="Sort by" :choices="sorts" /></SettingRow>
    <SettingRow title="Library opens with">
      <ChoiceGroup :model-value="settings!.start_page" label="Library opens with" :choices="pages" @update:model-value="change({ start_page: $event })" />
    </SettingRow>
    <SwitchRow title="Run in the background" note="Closing the window leaves Coundition open. Ctrl+Q quits." :model-value="settings!.keep_running" @update:model-value="change({ keep_running: $event })" />
  </SettingGroup>
  <PlaySettings />
</template>

<style scoped>
.tile {
  flex: 1;
  gap: 4px;
  min-width: 0;
  padding: 8px 16px;
}
</style>

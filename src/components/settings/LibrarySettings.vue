<script setup lang="ts">
import { LayoutGrid, List } from '@lucide/vue'
import { useView, type CoverSize, type Sort } from '../../composables/useView'
import { sortNames } from '../../lib/listMenus'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import TileButton from '../ui/TileButton.vue'
import SettingGroup from './SettingGroup.vue'

const { layout, coverSize, sort } = useView()
const sizes: { value: CoverSize; label: string }[] = [
  { value: 'small', label: 'Small' },
  { value: 'medium', label: 'Medium' },
  { value: 'large', label: 'Large' },
]
const sorts = (Object.keys(sortNames) as Sort[]).map((value) => ({ value, label: sortNames[value] }))
</script>

<template>
  <SettingGroup title="Show games as" tiles>
    <TileButton :icon="LayoutGrid" label="Covers" :chosen="layout === 'covers'" @click="layout = 'covers'" />
    <TileButton :icon="List" label="List" :chosen="layout === 'table'" @click="layout = 'table'" />
  </SettingGroup>
  <SettingGroup>
    <SettingRow v-if="layout === 'covers'" title="Cover size"><ChoiceGroup v-model="coverSize" label="Cover size" :choices="sizes" /></SettingRow>
    <SettingRow title="Sort by"><SelectButton v-model="sort" label="Sort by" :choices="sorts" /></SettingRow>
  </SettingGroup>
</template>

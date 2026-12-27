<script setup lang="ts">
import { useSettings } from '../../composables/useSettings'
import { useView } from '../../composables/useView'
import { sortNames } from '../../lib/menus'
import type { Sort } from '../../composables/useView'
import ChoiceGroup from '../ui/ChoiceGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'
import SettingRow from './SettingRow.vue'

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
  <section>
    <h2>Library</h2>
    <div class="card">
      <SettingRow title="First page" note="The page Coundition shows when it opens.">
        <ChoiceGroup :model-value="settings!.start_page" label="First page" :choices="pages" @update:model-value="change({ start_page: $event })" />
      </SettingRow>
      <SettingRow title="Show games as" note="Covers show the artwork. The list adds store, status, and size columns.">
        <ChoiceGroup v-model="layout" label="Show games as" :choices="layouts" />
      </SettingRow>
      <SettingRow title="Sort games by">
        <SelectButton v-model="sort" label="Sort games by" :choices="sorts" />
      </SettingRow>
    </div>
  </section>
  <section>
    <h2>Window</h2>
    <div class="card">
      <SettingRow title="Minimize while playing" note="Coundition steps aside when a game starts and comes back when you close it.">
        <ToggleSwitch
          :model-value="settings!.minimize_while_playing"
          label="Minimize while playing"
          @update:model-value="change({ minimize_while_playing: $event })"
        />
      </SettingRow>
    </div>
  </section>
</template>

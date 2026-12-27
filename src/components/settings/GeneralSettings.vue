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
      <SettingRow title="First page" note="What you see when Coundition opens.">
        <ChoiceGroup :model-value="settings!.start_page" label="First page" :choices="pages" @update:model-value="change({ start_page: $event })" />
      </SettingRow>
      <SettingRow title="Show games as" note="The list also shows store, status, and size.">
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
      <SettingRow title="Keep running in the background" note="Closing the window leaves Coundition open. To quit, press Ctrl+Q or use the tray icon.">
        <ToggleSwitch :model-value="settings!.keep_running" label="Keep running in the background" @update:model-value="change({ keep_running: $event })" />
      </SettingRow>
      <SettingRow title="Minimize while playing" note="The window comes back when you close the game.">
        <ToggleSwitch
          :model-value="settings!.minimize_while_playing"
          label="Minimize while playing"
          @update:model-value="change({ minimize_while_playing: $event })"
        />
      </SettingRow>
    </div>
  </section>
</template>

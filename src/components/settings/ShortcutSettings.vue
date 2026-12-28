<script setup lang="ts">
import { shortcuts } from '../../lib/shortcuts'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'

const named = (group: string) => shortcuts.filter((shortcut) => shortcut.group === group).map(({ key, label }) => ({ keys: ['Ctrl', key.toUpperCase()], label }))
const groups = [
  { title: 'Go to', rows: named('Go to') },
  {
    title: 'Games',
    rows: [...named('Games'), { keys: ['Arrow keys'], label: 'Move between games' }, { keys: ['Enter'], label: 'Play or install the selected game' }],
  },
  { title: 'App', rows: named('App') },
]
</script>

<template>
  <SettingGroup v-for="group in groups" :key="group.title" :title="group.title" dense>
    <SettingRow v-for="{ keys, label } in group.rows" :key="label" :title="label">
      <span class="keys"><kbd v-for="key in keys" :key="key">{{ key }}</kbd></span>
    </SettingRow>
  </SettingGroup>
</template>

<style scoped>
.keys {
  display: flex;
  gap: 4px;
}

kbd {
  min-width: 24px;
  padding: 2px 8px;
  border-radius: var(--small);
  background: var(--raised);
  font: inherit;
  text-align: center;
}
</style>

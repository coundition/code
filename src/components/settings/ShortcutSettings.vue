<script setup lang="ts">
import { shortcuts } from '../../lib/menus'
import SettingsSection from './SettingsSection.vue'

const keys = [
  ...shortcuts.map(({ key, label }) => ({ keys: `Ctrl+${key.toUpperCase()}`, label })),
  { keys: 'Arrow keys', label: 'Move between games' },
  { keys: 'Enter', label: 'Play or install' },
]
</script>

<template>
  <SettingsSection title="Keyboard">
    <dl>
      <div v-for="entry in keys" :key="entry.keys">
        <dt>{{ entry.keys }}</dt>
        <dd>{{ entry.label }}</dd>
      </div>
    </dl>
  </SettingsSection>
</template>

<style scoped>
dl {
  margin: 0;
  padding: 6px 0;
  columns: 2 220px;
  column-gap: 24px;
}

div {
  display: grid;
  grid-template-columns: 76px 1fr;
  gap: 12px;
  padding-bottom: 8px;
  break-inside: avoid;
}

dt {
  color: var(--dim);
}

dd {
  margin: 0;
}
</style>

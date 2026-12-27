<script setup lang="ts">
import { shortcuts } from '../../lib/shortcuts'

const keys = [
  ...shortcuts.map(({ key, label }) => ({ keys: `Ctrl+${key.toUpperCase()}`, label })),
  { keys: 'Arrow keys', label: 'Move between games' },
  { keys: 'Enter', label: 'Play or install the selected game' },
]
</script>

<template>
  <dl>
    <template v-for="entry in keys" :key="entry.keys">
      <dt>{{ entry.label }}</dt>
      <dd>{{ entry.keys }}</dd>
    </template>
  </dl>
</template>

<style scoped>
dl {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 12px 24px;
  margin: 0;
}

dt {
  font-weight: 500;
}

dd {
  margin: 0;
  text-align: right;
  color: var(--dim);
}
</style>

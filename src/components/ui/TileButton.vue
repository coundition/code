<script setup lang="ts">
import type { Component } from 'vue'

withDefaults(defineProps<{ icon: Component; label: string; note?: string; chosen?: boolean }>(), { chosen: undefined })
</script>

<template>
  <button type="button" class="tile" :aria-pressed="chosen">
    <component :is="icon" :size="26" :stroke-width="1.75" />
    <span>{{ label }}</span>
    <small v-if="note">{{ note }}</small>
  </button>
</template>

<style scoped>
.tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  min-height: 112px;
  padding: 16px 12px;
  border-radius: var(--round);
  background: var(--row);
  font-weight: 500;
}

.tile:hover {
  background: var(--raised);
}

.tile:active {
  background: var(--raised-press);
}

svg {
  margin-bottom: 8px;
}

small {
  color: var(--dim);
  font-size: 13px;
  font-weight: 400;
}

[aria-pressed='false'] {
  color: var(--dim);
}

[aria-pressed='true'],
[aria-pressed='true']:hover {
  background: var(--over);
}
</style>

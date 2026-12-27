<script setup lang="ts">
import type { Component } from 'vue'

interface Props {
  label: string
  icon: Component
  tip?: string
  size?: number
  look?: 'quiet' | 'filled' | 'cover'
  small?: boolean
  danger?: boolean
  solid?: boolean
}

withDefaults(defineProps<Props>(), { size: 16, look: 'quiet' })
</script>

<template>
  <button v-tip="tip" type="button" class="icon" :class="[look, { small, danger }]" :aria-label="label">
    <component :is="icon" :size="size" :fill="solid ? 'currentColor' : 'none'" />
  </button>
</template>

<style scoped>
.icon {
  display: grid;
  flex: none;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: var(--round);
}

.icon:disabled {
  opacity: 0.6;
  pointer-events: none;
}

.small {
  width: 24px;
  height: 24px;
  border-radius: var(--small);
}

.quiet {
  color: var(--dim);
}

.quiet:hover {
  background: var(--hover);
  color: var(--fg);
}

.quiet:active {
  background: var(--press);
}

.quiet[aria-pressed='true'] {
  background: var(--on);
  color: var(--fg);
}

.filled {
  background: var(--raised);
}

.cover {
  width: 36px;
  height: 36px;
  border-radius: 50%;
  background: color-mix(in srgb, var(--bg) 70%, transparent);
}

.filled:hover,
.cover:hover {
  background: var(--raised-hover);
}

.filled:active,
.cover:active {
  background: var(--raised-press);
}

.danger:hover {
  background: var(--danger);
  color: var(--white);
}

.danger:active {
  background: var(--danger-press);
}
</style>

<script setup lang="ts">
import type { Component } from 'vue'

withDefaults(defineProps<{ look?: 'normal' | 'main' | 'play' | 'danger' | 'quiet'; icon?: Component; iconSize?: number; solid?: boolean }>(), {
  look: 'normal',
  iconSize: 14,
})
</script>

<template>
  <button type="button" class="btn" :class="look">
    <component :is="icon" v-if="icon" :size="iconSize" :fill="solid ? 'currentColor' : 'none'" />
    <slot />
  </button>
</template>

<style scoped>
.btn {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 32px;
  padding: 0 13px;
  border-radius: var(--round);
  background: var(--raised);
  font-weight: 500;
  white-space: nowrap;
}

.btn:hover {
  background: var(--raised-hover);
}

.btn:active {
  background: var(--raised-press);
}

.btn:disabled {
  opacity: 0.6;
  pointer-events: none;
}

.main {
  background: var(--light);
  color: var(--bg);
}

.main:hover {
  background: var(--light-hover);
}

.main:active {
  background: var(--light-press);
}

.play {
  background: var(--play);
  color: var(--white);
}

.play:hover {
  background: var(--play-hover);
}

.play:active {
  background: var(--play-press);
}

.danger {
  color: var(--bad);
}

.danger:hover {
  background: var(--danger);
  color: var(--white);
}

.danger:active {
  background: var(--danger-press);
}

.quiet {
  background: none;
  color: var(--dim);
  font-weight: inherit;
}

.quiet:hover {
  background: var(--hover);
  color: var(--fg);
}

.quiet:active {
  background: var(--press);
}

.quiet[aria-current] {
  background: var(--on);
  color: var(--fg);
}
</style>

<script setup lang="ts">
import type { Component } from 'vue'
import PressArea from '../ui/PressArea.vue'

defineProps<{ label: string; icon?: Component; count?: number; current: boolean }>()
</script>

<template>
  <PressArea class="item" :aria-current="current ? 'page' : undefined">
    <slot name="icon"><component :is="icon" :size="15" /></slot>
    <span>{{ label }}</span>
    <slot name="end"><small v-if="count">{{ count }}</small></slot>
  </PressArea>
</template>

<style scoped>
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  height: 32px;
  padding: 0 10px;
}

.item :deep(svg) {
  flex: none;
  color: var(--dim);
}

.item[aria-current] :deep(svg) {
  color: var(--fg);
}

span {
  flex: 1;
  min-width: 0;
}

small {
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
</style>

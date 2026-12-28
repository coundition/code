<script setup lang="ts">
import type { Component } from 'vue'
import { ExternalLink } from '@lucide/vue'
import PressArea from '../ui/PressArea.vue'

defineProps<{ label: string; icon: Component }>()
</script>

<template>
  <PressArea class="link"><component :is="icon" :size="16" /><span>{{ label }}</span><ExternalLink class="out" :size="14" /></PressArea>
</template>

<style scoped>
.link {
  display: flex;
  align-items: center;
  gap: 12px;
  font-weight: 500;
}

button.link:enabled:hover {
  background: var(--raised);
}

button.link:enabled:active {
  background: var(--raised-press);
}

span {
  flex: 1;
}

.out {
  color: var(--dim);
}
</style>

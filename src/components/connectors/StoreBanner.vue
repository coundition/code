<script setup lang="ts">
import { storeNames } from '../../lib/stores'
import type { Store } from '../../types/game'
import StoreIcon from '../ui/StoreIcon.vue'

defineProps<{ store: Store; notes?: string[] }>()
</script>

<template>
  <section :class="{ low: !$slots.default }" :style="{ background: `var(--${store}, var(--row))` }">
    <StoreIcon :store="store" :size="28" />
    <div class="name">
      <h2><slot name="title">{{ storeNames[store] }}</slot></h2>
      <p v-for="note in notes" :key="note">{{ note }}</p>
    </div>
    <slot />
  </section>
</template>

<style scoped>
section {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 16px;
  min-height: 128px;
  padding: 12px 16px 12px 24px;
  border-radius: var(--round);
}

.low {
  min-height: 64px;
}

.name {
  flex: 1 0 224px;
  min-width: 0;
}

h2 {
  font-size: 17px;
}

p {
  overflow-wrap: anywhere;
}

p,
section :deep(label),
section :deep(.under) {
  color: color-mix(in srgb, var(--white) 72%, transparent);
}

section :deep(.btn.normal),
section :deep(.input) {
  background: color-mix(in srgb, var(--white) 12%, transparent);
}

section :deep(.btn.normal:hover),
section :deep(.input:hover) {
  background: color-mix(in srgb, var(--white) 20%, transparent);
}

section :deep(.btn.normal:active) {
  background: color-mix(in srgb, var(--white) 8%, transparent);
}
</style>

<script setup lang="ts">
import { storeNames } from '../../lib/stores'
import type { Store } from '../../types/game'
import StoreIcon from '../ui/StoreIcon.vue'

defineProps<{ store: Store; note?: string }>()
</script>

<template>
  <div class="store">
    <StoreIcon :store="store" :size="20" />
    <div class="name">
      <h3>{{ storeNames[store] }}</h3>
      <p v-if="note">{{ note }}</p>
    </div>
    <slot />
  </div>
</template>

<style scoped>
.store {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  min-height: 40px;
}

.name {
  flex: 1;
  min-width: 0;
}

h3 {
  margin: 0;
  font-size: inherit;
  font-weight: 500;
}

p {
  color: var(--dim);
  overflow-wrap: anywhere;
}
</style>

<script setup lang="ts">
import { storeNames } from '../../lib/stores'
import type { Store } from '../../types/game'
import StoreIcon from '../ui/StoreIcon.vue'

defineProps<{ store: Store; note: string }>()
</script>

<template>
  <article>
    <header>
      <span class="icon"><StoreIcon :store="store" :size="24" /></span>
      <div>
        <h3>{{ storeNames[store] }}</h3>
        <p>{{ note }}</p>
      </div>
      <slot name="state" />
    </header>
    <slot />
  </article>
</template>

<style scoped>
article {
  display: grid;
  align-content: start;
  gap: 16px;
  padding: 16px;
  border-radius: 8px;
  background: var(--side);
}

header {
  display: flex;
  align-items: center;
  gap: 14px;
}

.icon {
  display: grid;
  flex: none;
  place-items: center;
  width: 48px;
  height: 48px;
  border-radius: 8px;
  background: var(--raised);
}

div {
  flex: 1;
  min-width: 0;
}

h3 {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
}

p {
  color: var(--dim);
}
</style>

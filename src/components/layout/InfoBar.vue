<script setup lang="ts">
import { X } from '@lucide/vue'
import { useNotice } from '../../composables/useNotice'

const { notice, dismiss } = useNotice()
</script>

<template>
  <div class="place" aria-live="polite">
    <div v-if="notice" class="note" :class="{ error: notice.error }">
      <p>{{ notice.text }}</p>
      <button v-tip class="btn icon" aria-label="Dismiss" @click="dismiss"><X :size="16" /></button>
    </div>
  </div>
</template>

<style scoped>
.place {
  position: fixed;
  bottom: 16px;
  left: 224px;
  z-index: 20;
  max-width: 420px;
}

.note {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 6px 6px 14px;
  border-radius: var(--large);
  background: var(--raised);
  box-shadow: 0 10px 32px rgba(0, 0, 0, 0.45);
}

.error {
  background: #6d231e;
}

p {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  user-select: text;
}
</style>

<script setup lang="ts">
import type { Component } from 'vue'
import { ChevronDown } from '@lucide/vue'
import BaseButton from './BaseButton.vue'
import IconButton from './IconButton.vue'

defineProps<{ text: string; count: number; icon: Component; label: string; menuLabel: string; on: boolean }>()
const emit = defineEmits<{ press: []; menu: [event: MouseEvent] }>()
</script>

<template>
  <div class="split" role="group" :aria-label="text">
    <BaseButton v-tip look="quiet" class="main" :icon="icon" :aria-label="label" :aria-current="on || undefined" @click="emit('press')">
      <span>{{ text }}</span> <small>{{ count }}</small>
    </BaseButton>
    <IconButton class="arrow" :label="menuLabel" :icon="ChevronDown" :size="13" aria-haspopup="menu" :aria-pressed="on" @click="emit('menu', $event)" />
  </div>
</template>

<style scoped>
.split {
  display: flex;
  flex: none;
  gap: 1px;
}

.split .main {
  padding: 0 8px 0 10px;
  border-radius: var(--round) 0 0 var(--round);
}

.split .arrow {
  width: 22px;
  border-radius: 0 var(--round) var(--round) 0;
}

span {
  color: var(--fg);
}

small {
  font-size: 12px;
}

@container (max-width: 780px) {
  .split .main {
    width: 30px;
    padding: 0;
  }

  .split .arrow {
    width: 18px;
  }

  span,
  small {
    display: none;
  }
}
</style>

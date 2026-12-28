<script setup lang="ts">
defineProps<{ label: string; chosen: boolean }>()
</script>

<template>
  <button type="button" class="tile" :aria-pressed="chosen">
    <slot />
    <span>{{ label }}</span>
  </button>
</template>

<style scoped>
.tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 16px 16px 12px;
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

[aria-pressed='false'] {
  color: var(--dim);
}

[aria-pressed='true'],
[aria-pressed='true']:hover {
  background: var(--over);
}
</style>

<script setup lang="ts">
defineProps<{ label: string; disabled?: boolean }>()
const on = defineModel<boolean>({ required: true })
</script>

<template>
  <button role="switch" :aria-checked="on" :aria-label="label" :disabled="disabled" @click="on = !on"><i /></button>
</template>

<style scoped>
button {
  flex: none;
  width: 38px;
  height: 22px;
  padding: 3px;
  border-radius: 11px;
  background: var(--track);
}

button:hover {
  background: var(--track-hover);
}

button:active {
  background: var(--over);
}

button[aria-checked='true'] {
  background: var(--light);
}

button[aria-checked='true']:hover {
  background: var(--light-hover);
}

button[aria-checked='true']:active {
  background: var(--light-press);
}

button:disabled {
  opacity: 0.45;
  pointer-events: none;
}

i {
  display: block;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: var(--white);
  transition: transform 120ms;
}

[aria-checked='true'] i {
  background: var(--bg);
  transform: translateX(16px);
}
</style>

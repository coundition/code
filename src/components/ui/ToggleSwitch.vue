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
  height: 20px;
  padding: 5px 6px;
  border-radius: 5px;
  background: #46464b;
}

button:hover {
  background: #55555b;
}

button:active {
  background: #3b3b3f;
}

button[aria-checked='true'] {
  background: #e4e4e6;
}

button[aria-checked='true']:hover {
  background: #fff;
}

button[aria-checked='true']:active {
  background: #c4c4c8;
}

button:disabled {
  opacity: 0.45;
  pointer-events: none;
}

i {
  display: block;
  width: 10px;
  height: 10px;
  border-radius: 1px;
  background: #fff;
  transform: rotate(45deg);
  transition: transform 120ms;
}

[aria-checked='true'] i {
  background: var(--bg);
  transform: translateX(16px) rotate(45deg);
}
</style>

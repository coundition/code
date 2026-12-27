<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'

defineProps<{ title: string }>()
const emit = defineEmits<{ close: [] }>()
const box = ref<HTMLDialogElement>()

onMounted(() => box.value?.showModal())
onUnmounted(() => box.value?.close())
</script>

<template>
  <dialog ref="box" :aria-label="title" @cancel.prevent="emit('close')">
    <h2>{{ title }}</h2>
    <slot />
    <footer><slot name="footer" /></footer>
  </dialog>
</template>

<style scoped>
dialog {
  width: 420px;
  padding: 20px;
  border: 0;
  border-radius: 9px;
  background: var(--side);
  color: var(--fg);
  box-shadow: 0 16px 48px rgba(0, 0, 0, 0.5);
}

dialog[open] {
  display: grid;
  gap: 16px;
}

dialog::backdrop {
  background: rgba(0, 0, 0, 0.5);
}

footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
</style>

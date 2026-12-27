<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'

defineProps<{ title: string; wide?: boolean }>()
const emit = defineEmits<{ close: [] }>()
const box = ref<HTMLDialogElement>()

onMounted(() => box.value?.showModal())
onUnmounted(() => box.value?.close())
</script>

<template>
  <dialog ref="box" :class="{ wide }" :aria-label="title" @cancel.prevent="emit('close')" @pointerdown.self="wide && emit('close')">
    <slot name="header"><h2>{{ title }}</h2></slot>
    <slot />
    <footer v-if="$slots.footer"><slot name="footer" /></footer>
  </dialog>
</template>

<style scoped>
dialog {
  width: 420px;
  padding: 20px;
  border: 0;
  border-radius: var(--large);
  background: var(--side);
  color: var(--fg);
  box-shadow: 0 16px 48px rgba(0, 0, 0, 0.5);
}

dialog[open] {
  display: grid;
  gap: 16px;
}

.wide {
  width: min(1040px, 100vw - 64px);
  max-width: none;
  max-height: min(780px, 100vh - 48px);
  padding: 0;
}

.wide[open] {
  grid-template-rows: auto minmax(0, 1fr);
  gap: 0;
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

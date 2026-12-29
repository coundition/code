<script setup lang="ts">
import LogoMark from '../ui/LogoMark.vue'
</script>

<template>
  <div class="brand" data-tauri-drag-region><LogoMark /> <strong>Coundition</strong></div>
</template>

<style scoped>
.brand {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 52px;
  padding: 0 10px;
}

.brand > * {
  pointer-events: none;
}

.brand svg {
  width: 22px;
}

strong {
  font: 700 16px/1 var(--logo);
}
</style>

<script setup lang="ts">
defineProps<{ percent: number }>()
</script>

<template>
  <div class="progress"><i :style="{ width: `${percent}%` }" /></div>
</template>

<style scoped>
.progress {
  overflow: hidden;
  height: 6px;
  border-radius: var(--small);
  background: var(--raised);
}

i {
  display: block;
  height: 100%;
  border-radius: var(--small);
  background: var(--load);
}
</style>

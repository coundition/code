<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 15 })
</script>

<template>
  <svg viewBox="0 0 4 4" :width="size" :height="size" aria-hidden="true">
    <path d="M2 0l1 1-1 1-1-1z" />
    <path d="M3 1l1 1-1 1-1-1z" />
    <path d="M2 2l1 1-1 1-1-1z" />
    <path d="M1 1l1 1-1 1-1-1z" />
  </svg>
</template>

<style scoped>
svg {
  flex: none;
}

path {
  fill: var(--fg);
  animation: fade 960ms steps(8) infinite;
}

path:nth-child(2) {
  animation-delay: -720ms;
}

path:nth-child(3) {
  animation-delay: -480ms;
}

path:nth-child(4) {
  animation-delay: -240ms;
}

@keyframes fade {
  from {
    opacity: 1;
  }

  to {
    opacity: 0.15;
  }
}
</style>

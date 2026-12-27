<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 15 })

const DOTS = 8
const STEP = 120

const dots = Array.from({ length: DOTS }, (_, index) => {
  const angle = (index / DOTS) * 2 * Math.PI
  return { x: 8 + 6.4 * Math.sin(angle), y: 8 - 6.4 * Math.cos(angle), delay: `${(index - DOTS) * STEP}ms` }
})
</script>

<template>
  <svg viewBox="0 0 16 16" :width="size" :height="size" aria-hidden="true">
    <circle v-for="dot in dots" :key="dot.delay" :cx="dot.x" :cy="dot.y" r="1.5" :style="{ animationDelay: dot.delay }" />
  </svg>
</template>

<style scoped>
svg {
  flex: none;
}

circle {
  fill: var(--fg);
  animation: fade 960ms steps(8) infinite;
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

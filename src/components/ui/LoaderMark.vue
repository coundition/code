<script setup lang="ts">
withDefaults(defineProps<{ size?: number }>(), { size: 16 })
</script>

<template>
  <svg viewBox="0 0 38 38" :width="size" :height="size" aria-hidden="true">
    <circle class="ring" cx="19" cy="19" r="15.9155" />
    <circle class="arc" cx="19" cy="19" r="15.9155" />
  </svg>
</template>

<style scoped>
svg {
  flex: none;
}

circle {
  fill: none;
  stroke: var(--fg);
  stroke-width: 5;
}

.ring {
  opacity: 0.16;
}

.arc {
  stroke-linecap: round;
  transform-origin: 19px 19px;
  animation:
    turn 1.8s linear infinite,
    stretch 1.4s ease-in-out infinite;
}

@keyframes turn {
  to {
    transform: rotate(360deg);
  }
}

@keyframes stretch {
  0% {
    stroke-dasharray: 4 96;
    stroke-dashoffset: 0;
  }

  50% {
    stroke-dasharray: 68 32;
    stroke-dashoffset: -18;
  }

  100% {
    stroke-dasharray: 4 96;
    stroke-dashoffset: -100;
  }
}
</style>

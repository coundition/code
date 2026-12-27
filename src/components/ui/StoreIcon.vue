<script setup lang="ts">
import { storeIcons } from '../../lib/stores'
import type { Store } from '../../types/game'

withDefaults(defineProps<{ store: Store; size?: number }>(), { size: 15 })
</script>

<template>
  <svg viewBox="0 0 24 24" :width="size" :height="size" fill="currentColor" aria-hidden="true"><path :d="storeIcons[store]" /></svg>
</template>

<style scoped>
svg {
  flex: none;
}
</style>

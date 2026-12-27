<script setup lang="ts">
import { WifiOff } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import LoaderMark from '../ui/LoaderMark.vue'

const help = 'No internet. You can still play installed games. Click to check again.'
const { online, checking, check } = useNetwork()
</script>

<template>
  <div role="status">
    <button v-if="!online" :aria-description="help" @click="check">
      <LoaderMark v-if="checking" :size="13" />
      <WifiOff v-else :size="13" />
      Offline
    </button>
  </div>
</template>

<style scoped>
div {
  flex: none;
}

button {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 26px;
  padding: 0 10px;
  border-radius: 13px;
  background: var(--raised);
  font-size: 12px;
  font-weight: 500;
}

button:hover {
  background: var(--raised-hover);
}

button:active {
  background: var(--raised-press);
}
</style>

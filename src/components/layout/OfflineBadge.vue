<script setup lang="ts">
import { LoaderCircle, WifiOff } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'

const help = 'No internet connection. Installed games can still start. Click to check again.'
const { online, checking, check } = useNetwork()
</script>

<template>
  <div role="status">
    <button v-if="!online" v-tip="help" :aria-description="help" @click="check">
      <LoaderCircle v-if="checking" class="spin" :size="13" />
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
  gap: 6px;
  height: 26px;
  padding: 0 10px;
  border-radius: 13px;
  background: var(--raised);
  font-size: 12px;
  font-weight: 500;
}

button:hover {
  background: #36363a;
}

button:active {
  background: #232326;
}
</style>

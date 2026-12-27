<script setup lang="ts">
import { WifiOff } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import BaseButton from '../ui/BaseButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'

const help = 'No internet. You can still play installed games. Click to check again.'
const { online, checking, check } = useNetwork()
</script>

<template>
  <div role="status">
    <BaseButton v-if="!online" :aria-description="help" @click="check" class="badge" :icon="checking ? LoaderMark : WifiOff" :icon-size="13">Offline</BaseButton>
  </div>
</template>

<style scoped>
div {
  flex: none;
}

.badge {
  height: 26px;
  padding: 0 10px;
  border-radius: 13px;
  font-size: 12px;
}
</style>

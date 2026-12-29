<script setup lang="ts">
import { useAccounts } from '../../composables/useAccounts'
import { connectable } from '../../lib/stores'
import SignIn from './SignIn.vue'
import StoreBanner from './StoreBanner.vue'
import StoreConnector from './StoreConnector.vue'

const { connected } = useAccounts()
</script>

<template>
  <div class="page">
    <template v-for="store in connectable" :key="store">
      <StoreConnector v-if="connected.includes(store)" :store="store" />
      <StoreBanner v-else :store="store"><SignIn :store="store" /></StoreBanner>
    </template>
    <StoreBanner store="itch" :notes="['Still in development']" />
  </div>
</template>

<style scoped>
.page {
  display: grid;
  flex: 1;
  grid-template-columns: minmax(0, 1fr);
  grid-auto-rows: max-content;
  align-content: start;
  gap: 8px;
  min-height: 0;
  overflow-y: auto;
  padding: 4px 20px 24px;
}
</style>

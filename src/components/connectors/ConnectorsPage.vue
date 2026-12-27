<script setup lang="ts">
import { useAccounts } from '../../composables/useAccounts'
import { connectable } from '../../lib/stores'
import SignIn from './SignIn.vue'
import StoreConnector from './StoreConnector.vue'
import StoreRow from './StoreRow.vue'

const { connected } = useAccounts()
</script>

<template>
  <div class="page">
    <template v-for="store in connectable" :key="store">
      <StoreConnector v-if="connected.includes(store)" :store="store" />
      <StoreRow v-else :store="store"><SignIn :store="store" /></StoreRow>
    </template>
    <StoreRow store="steam" note="Still in development" />
  </div>
</template>

<style scoped>
.page {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 16px;
  min-height: 0;
  overflow-y: auto;
  padding: 4px 20px 24px;
}

.page > * {
  max-width: 640px;
}
</style>

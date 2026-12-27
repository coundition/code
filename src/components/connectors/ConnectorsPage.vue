<script setup lang="ts">
import { computed } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { connectable } from '../../lib/stores'
import ConnectorCard from './ConnectorCard.vue'
import SignIn from './SignIn.vue'
import StoreConnector from './StoreConnector.vue'

const { connected } = useAccounts()
const open = computed(() => connectable.filter((store) => !connected.value.includes(store)))
</script>

<template>
  <div class="page">
    <section>
      <h2>Connected</h2>
      <div class="stores wide">
        <StoreConnector v-for="store in connected" :key="store" :store="store" />
      </div>
    </section>
    <section>
      <h2>Add a store</h2>
      <div class="stores">
        <ConnectorCard v-for="store in open" :key="store" :store="store" note="Not connected">
          <SignIn :store="store" />
        </ConnectorCard>
        <ConnectorCard store="steam" note="In development. You can't connect it yet.">
          <template #state><button class="btn" disabled>Connect</button></template>
        </ConnectorCard>
      </div>
    </section>
  </div>
</template>

<style scoped>
.page {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 28px;
  min-height: 0;
  overflow-y: scroll;
  padding: 4px 10px 28px 20px;
}

h2 {
  margin-bottom: 10px;
}

.stores {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 12px;
}

.wide {
  grid-template-columns: repeat(auto-fit, minmax(460px, 1fr));
}
</style>

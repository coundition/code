<script setup lang="ts">
import ConnectorCard from './ConnectorCard.vue'
import EpicConnector from './EpicConnector.vue'

const later = ['gog', 'steam'] as const
</script>

<template>
  <div class="page">
    <section>
      <h2>Connected</h2>
      <EpicConnector />
    </section>
    <section>
      <h2>Add a store</h2>
      <div class="stores">
        <ConnectorCard v-for="store in later" :key="store" :store="store" note="In development. You can't connect it yet.">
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
</style>

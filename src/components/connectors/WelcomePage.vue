<script setup lang="ts">
import { connectable } from '../../composables/useAccounts'
import LogoMark from '../ui/LogoMark.vue'
import ConnectorCard from './ConnectorCard.vue'
import SignIn from './SignIn.vue'
</script>

<template>
  <main>
    <div class="box">
      <LogoMark />
      <h1>Connect a store</h1>
      <p>Your games show up here after you sign in. Coundition downloads them and runs them with Proton. You can add the other store later.</p>
      <ConnectorCard v-for="store in connectable" :key="store" :store="store" note="Not connected">
        <SignIn :store="store" />
      </ConnectorCard>
    </div>
  </main>
</template>

<style scoped>
main {
  display: grid;
  flex: 1;
  place-content: center;
  min-height: 0;
  overflow-y: auto;
  padding-bottom: 52px;
}

.box {
  display: grid;
  gap: 14px;
  width: 380px;
}

.box > svg {
  width: 44px;
  margin-bottom: 6px;
}

h1 {
  margin-bottom: -8px;
  font-size: 17px;
}

p {
  color: var(--dim);
}
</style>

<script setup lang="ts">
import { connectable } from '../../lib/stores'
import LogoMark from '../ui/LogoMark.vue'
import SignIn from './SignIn.vue'
import StoreRow from './StoreRow.vue'
</script>

<template>
  <main>
    <div class="box">
      <LogoMark />
      <h1>Connect a store</h1>
      <p>Sign in and your games show up here.</p>
      <StoreRow v-for="store in connectable" :key="store" :store="store">
        <SignIn :store="store" />
      </StoreRow>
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
  gap: 16px;
  width: 420px;
}

.box > svg {
  width: 44px;
  margin-bottom: 6px;
}

h1 {
  margin-bottom: -8px;
}

p {
  color: var(--dim);
}
</style>

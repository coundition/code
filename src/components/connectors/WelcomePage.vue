<script setup lang="ts">
import { connectable } from '../../lib/stores'
import LogoMark from '../ui/LogoMark.vue'
import SignIn from './SignIn.vue'
import StoreRow from './StoreRow.vue'
</script>

<template>
  <main>
    <LogoMark />
    <div class="box">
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
  display: flex;
  flex: 1;
  align-items: safe center;
  justify-content: center;
  gap: clamp(48px, 8vw, 128px);
  min-height: 0;
  overflow-y: auto;
  padding-bottom: 52px;
}

.box {
  display: grid;
  gap: 16px;
  width: 420px;
}

main > svg {
  flex: none;
  width: 240px;
}

@media (min-width: 1100px) {
  main > svg {
    width: 320px;
  }
}

@media (min-width: 1500px) {
  main > svg {
    width: 400px;
  }
}

h1 {
  margin-bottom: -8px;
}

p {
  color: var(--dim);
}
</style>

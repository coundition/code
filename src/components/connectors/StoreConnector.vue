<script setup lang="ts">
import { ref } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { storeNames } from '../../lib/stores'
import type { Connectable } from '../../types/game'
import ModalShell from '../ui/ModalShell.vue'
import StoreRow from './StoreRow.vue'

const props = defineProps<{ store: Connectable }>()
const { accounts, signOut } = useAccounts()
const asking = ref(false)

function disconnect() {
  asking.value = false
  signOut(props.store)
}
</script>

<template>
  <StoreRow :store="store" :note="`Signed in as ${accounts[store]}`">
    <button class="btn" :aria-label="`Disconnect ${storeNames[store]}`" @click="asking = true">Disconnect</button>
    <ModalShell v-if="asking" :title="`Disconnect ${storeNames[store]}?`" @close="asking = false">
      <p>Your {{ storeNames[store] }} games will disappear from the library until you sign in again. Installed games stay on your disk.</p>
      <template #footer>
        <button class="btn" @click="asking = false">Cancel</button>
        <button class="btn danger" @click="disconnect">Disconnect</button>
      </template>
    </ModalShell>
  </StoreRow>
</template>

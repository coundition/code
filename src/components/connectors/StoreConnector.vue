<script setup lang="ts">
import { computed, ref } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { bytes } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Connectable } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import StoreCovers from './StoreCovers.vue'
import StoreRow from './StoreRow.vue'

const props = defineProps<{ store: Connectable }>()
const { accounts, signOut } = useAccounts()
const { visible } = useSupport()
const { place } = useView()
const asking = ref(false)

const facts = computed(() => {
  const own = visible.value.filter((game) => game.store === props.store)
  const installed = own.filter((game) => game.installed)
  const list = [`${own.length} ${own.length === 1 ? 'game' : 'games'}`]
  if (installed.length) list.push(`${installed.length} installed`, `${bytes(installed.reduce((sum, game) => sum + game.installed!.size, 0))} on disk`)
  return list.join(', ')
})

function disconnect() {
  asking.value = false
  signOut(props.store)
}
</script>

<template>
  <section>
    <StoreRow :store="store" :note="`Signed in as ${accounts[store]}`">
      <span>{{ facts }}</span>
      <BaseButton :aria-label="`Show ${storeNames[store]} games`" @click="place = store">Show games</BaseButton>
      <BaseButton :aria-label="`Disconnect ${storeNames[store]}`" @click="asking = true">Disconnect</BaseButton>
      <ModalShell v-if="asking" :title="`Disconnect ${storeNames[store]}?`" @close="asking = false">
        <p>Your {{ storeNames[store] }} games will disappear from the library until you sign in again. Installed games stay on your disk.</p>
        <template #footer>
          <BaseButton @click="asking = false">Cancel</BaseButton>
          <BaseButton look="danger" @click="disconnect">Disconnect</BaseButton>
        </template>
      </ModalShell>
    </StoreRow>
    <StoreCovers :store="store" />
  </section>
</template>

<style scoped>
section {
  display: grid;
  gap: 12px;
}

span {
  margin-right: 4px;
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}
</style>

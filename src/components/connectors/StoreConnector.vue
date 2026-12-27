<script setup lang="ts">
import { computed, ref } from 'vue'
import { RefreshCw } from '@lucide/vue'
import { useAccounts } from '../../composables/useAccounts'
import { useNetwork } from '../../composables/useNetwork'
import { hasUpdate, useLibrary } from '../../composables/useLibrary'
import { useView } from '../../composables/useView'
import { bytes, playTime } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Connectable } from '../../types/game'
import LoaderMark from '../ui/LoaderMark.vue'
import ModalShell from '../ui/ModalShell.vue'
import ConnectorCard from './ConnectorCard.vue'

const props = defineProps<{ store: Connectable }>()
const { accounts, signOut } = useAccounts()
const { games, refreshing, refresh } = useLibrary()
const { place } = useView()
const { online } = useNetwork()
const busy = computed(() => refreshing.value.includes(props.store))
const asking = ref(false)

const own = computed(() => games.value.filter((game) => game.store === props.store))
const facts = computed<[string, string][]>(() => {
  const installed = own.value.filter((game) => game.installed)
  const played = own.value.reduce((sum, game) => sum + (game.played?.seconds ?? 0), 0)
  return [
    ['Games', String(own.value.length)],
    ['Installed', String(installed.length)],
    ['Updates', String(installed.filter(hasUpdate).length)],
    ['Size on disk', bytes(installed.reduce((sum, game) => sum + game.installed!.size, 0))],
    ['Played here', played ? playTime(played) : 'Not yet'],
  ]
})

function disconnect() {
  asking.value = false
  signOut(props.store)
}
</script>

<template>
  <ConnectorCard :store="store" :note="`Signed in as ${accounts[store]}`">
    <template #state><span class="on">Connected</span></template>
    <dl>
      <div v-for="[label, value] in facts" :key="label">
        <dt>{{ label }}</dt>
        <dd>{{ value }}</dd>
      </div>
    </dl>
    <footer>
      <button class="btn main" @click="place = store">Show games</button>
      <button class="btn" :disabled="busy || !online" @click="refresh(store)">
        <LoaderMark v-if="busy" :size="13" />
        <RefreshCw v-else :size="13" />
        {{ busy ? 'Refreshing' : 'Refresh' }}
      </button>
      <button class="btn danger" @click="asking = true">Disconnect</button>
    </footer>
  </ConnectorCard>

  <ModalShell v-if="asking" :title="`Disconnect ${storeNames[store]}?`" @close="asking = false">
    <p>Your {{ storeNames[store] }} games will disappear from the library until you sign in again. Installed games stay on your disk.</p>
    <template #footer>
      <button class="btn" @click="asking = false">Cancel</button>
      <button class="btn danger" @click="disconnect">Disconnect</button>
    </template>
  </ModalShell>
</template>

<style scoped>
.on {
  color: var(--live);
}

dl {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(96px, 1fr));
  gap: 12px;
  margin: 0;
  padding: 14px 0;
  border-block: 1px solid var(--line);
}

dt {
  color: var(--dim);
  font-size: 12px;
}

dd {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

footer {
  display: flex;
  gap: 8px;
}

.danger {
  margin-left: auto;
}
</style>

<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDownToLine, ArrowLeft, CircleUser, Library } from '@lucide/vue'
import { useAccounts } from '../../composables/useAccounts'
import { useDownloadCount } from '../../composables/useDownloadCount'
import { useLibrary } from '../../composables/useLibrary'
import { useShop } from '../../composables/useShop'
import { usePlace, type Place } from '../../composables/usePlace'
import { useView } from '../../composables/useView'
import { shopRows } from '../../lib/shops'
import { storeNames } from '../../lib/stores'
import type { Connectable } from '../../types/game'
import SideItem from '../layout/SideItem.vue'
import LoaderMark from '../ui/LoaderMark.vue'
import StoreIcon from '../ui/StoreIcon.vue'

const props = defineProps<{ store: Connectable }>()
const { enter } = usePlace()
const { place, open, stores } = useView()
const { openHome } = useShop()
const { refreshing } = useLibrary()
const { accounts } = useAccounts()
const { downloadCount } = useDownloadCount()

const others = computed(() => stores.value.filter(({ id }) => id !== props.store))
const count = computed(() => stores.value.find(({ id }) => id === props.store)?.count)

function go(next: Place) {
  if (place.value === next) openHome()
  else open(next)
}
</script>

<template>
  <nav aria-label="Coundition">
    <SideItem label="Back to Coundition" :icon="ArrowLeft" :current="false" @click="open('all')" />
  </nav>
  <nav :aria-label="storeNames[store]">
    <SideItem v-for="row in shopRows[store]" :key="row.id" :label="row.label" :icon="row.icon" :current="place === `${store}:${row.id}`" @click="go(`${store}:${row.id}`)" />
    <SideItem label="Library" :icon="Library" :count="count" :current="place === store" @click="open(store)">
      <template v-if="refreshing.includes(store)" #end><LoaderMark :size="13" role="img" aria-label="Refreshing" :aria-hidden="false" /></template>
    </SideItem>
    <SideItem label="Downloads" :icon="ArrowDownToLine" :count="downloadCount" :current="place === 'downloads'" @click="open('downloads')" />
    <SideItem :label="accounts[store] ?? 'Account'" :icon="CircleUser" :current="place === `${store}:account`" @click="go(`${store}:account`)" />
  </nav>
  <nav v-if="others.length" aria-label="Other stores">
    <h2>Other stores</h2>
    <SideItem v-for="other in others" :key="other.id" :label="other.name" :count="other.count" :current="false" @click="enter(other.id)">
      <template #icon><StoreIcon :store="other.id" /></template>
    </SideItem>
  </nav>
</template>

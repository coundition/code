import { computed, ref, watch } from 'vue'
import { shopAt, type ShopPlace } from '../lib/shops'
import { connectable } from '../lib/stores'
import type { Connectable, Store } from '../types/game'

export type Place = 'all' | 'downloads' | 'connectors' | 'hidden' | Store | ShopPlace | `in:${string}`

const place = ref<Place>('all')
const shop = computed(() => shopAt(place.value))
const current = computed(() => shop.value?.store ?? connectable.find((id) => id === place.value) ?? null)
const inside = ref<Connectable | null>(null)
watch(place, (now) => {
  const store = current.value
  if (store || now !== 'downloads') inside.value = store
}, { flush: 'sync' })

export const usePlace = () => ({ place, shop, current, inside })

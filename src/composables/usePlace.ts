import { computed, ref, watch } from 'vue'
import { shopAt, type ShopPlace } from '../lib/shops'
import { connectable } from '../lib/stores'
import type { Connectable, Store } from '../types/game'
import { useNetwork } from './useNetwork'

export type Place = 'all' | 'downloads' | 'connectors' | 'hidden' | Store | ShopPlace | `in:${string}`

const { online } = useNetwork()

const place = ref<Place>('all')
const shop = computed(() => shopAt(place.value))
const inside = ref<Connectable | null>(null)
const lastInside: Partial<Record<Connectable, Place>> = {}
watch(place, (now) => {
  const store = shop.value?.store ?? connectable.find((id) => id === now)
  if (store) lastInside[store] = now
  if (store || now !== 'downloads') inside.value = store ?? null
}, { flush: 'sync' })

function enter(store: Store) {
  const last = lastInside[store as Connectable] ?? `${store as Connectable}:store`
  place.value = online.value ? last : store
}

export const usePlace = () => ({ place, shop, inside, enter })

import { computed, ref, watch } from 'vue'
import { shopAt, type ShopPlace } from '../lib/shops'
import { connectable } from '../lib/stores'
import type { Connectable, Store } from '../types/game'
import { useNetwork } from './useNetwork'

export type Place = 'all' | 'downloads' | 'connectors' | 'hidden' | Store | ShopPlace | `in:${string}`

const { online } = useNetwork()

const place = ref<Place>('all')
const shop = computed(() => shopAt(place.value))
const current = computed(() => shop.value?.store ?? connectable.find((id) => id === place.value) ?? null)
const inside = ref<Connectable | null>(null)
const lastInside: Partial<Record<Connectable, Place>> = {}
watch(place, (now) => {
  const store = current.value
  if (store) lastInside[store] = now
  if (store || now !== 'downloads') inside.value = store
}, { flush: 'sync' })

function enter(store: Store) {
  const last = lastInside[store as Connectable] ?? `${store as Connectable}:store`
  place.value = online.value ? last : store
}

export const usePlace = () => ({ place, shop, current, inside, enter })

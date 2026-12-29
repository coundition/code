import type { Component } from 'vue'
import { Gift, Heart, Lightbulb, ShoppingBag } from '@lucide/vue'
import type { Connectable, Section } from '../types/game'

export type ShopPlace = `${Connectable}:${Section}`

export const shopRows: Record<Connectable, { id: Section; label: string; icon: Component }[]> = {
  epic: [
    { id: 'store', label: 'Store', icon: ShoppingBag },
    { id: 'wishlist', label: 'Wishlist', icon: Heart },
    { id: 'free', label: 'Free games', icon: Gift },
  ],
  gog: [
    { id: 'store', label: 'Store', icon: ShoppingBag },
    { id: 'wishlist', label: 'Wishlist', icon: Heart },
    { id: 'dreamlist', label: 'Dreamlist', icon: Lightbulb },
  ],
}

export function shopAt(place: string) {
  const [store, section] = place.split(':')
  return store in shopRows && section ? { store: store as Connectable, section: section as Section } : null
}

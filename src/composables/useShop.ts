import { computed, ref, watch } from 'vue'
import { backend, onShop } from '../lib/backend'
import { shopAt } from '../lib/shops'
import { connectable } from '../lib/stores'
import type { Area, Connectable, Section } from '../types/game'
import { useAccounts } from './useAccounts'
import { useDialogs } from './useDialogs'
import { useLibrary } from './useLibrary'
import { useMenu } from './useMenu'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'
import { usePlace, type Place } from './usePlace'

const { place, shop, current, inside } = usePlace()
const { connected } = useAccounts()
const { anyOpen } = useDialogs()
const { menu } = useMenu()
const { online } = useNetwork()
const { fail, say } = useNotice()
const { refresh } = useLibrary()

const area = ref<Area | null>(null)
const awake = ref(!document.hidden)
const pages = ref<Partial<Record<Connectable, { host: string; loading: boolean }>>>({})
const shownPlace: Partial<Record<Connectable, Place>> = {}
const visited = new Set<Connectable>()

const page = computed(() => (shop.value ? pages.value[shop.value.store] : undefined))
const visible = computed(() => (shop.value && area.value && online.value && awake.value && !anyOpen.value && !menu.value ? place.value : null))

function show(go: boolean) {
  const { store, section } = shop.value!
  shownPlace[store] = place.value
  visited.add(store)
  backend.openShop(store, section, area.value!, go).catch(fail)
}

function prepare() {
  const store = current.value
  if (!store || shop.value || shownPlace[store] || !online.value || !connected.value.includes(store)) return
  shownPlace[store] = `${store}:store`
  backend.prepareShop(store).catch(fail)
}

function hideOthers() {
  for (const store of connectable) {
    if (shownPlace[store] && shopAt(visible.value ?? '')?.store !== store) backend.hideShop(store).catch(fail)
  }
}

function refreshVisited() {
  for (const store of visited) {
    if (shop.value?.store === store || !online.value) continue
    visited.delete(store)
    refresh(store)
  }
}

function openHome() {
  if (visible.value) show(true)
}

function step(way: 'back' | 'forward' | 'reload') {
  if (shop.value) backend.stepShop(shop.value.store, way).catch(fail)
}

function openInBrowser() {
  if (shop.value) backend.openShopInBrowser(shop.value.store).catch(fail)
}

function follow(store: Connectable, section: Section) {
  const before = shownPlace[store]
  if (!before) return
  const now: Place = `${store}:${section}`
  shownPlace[store] = now
  if (place.value === before) place.value = now
}

function leave(store: Connectable) {
  delete shownPlace[store]
  delete pages.value[store]
  backend.closeShop(store).catch(fail)
}

async function start() {
  document.addEventListener('visibilitychange', () => (awake.value = !document.hidden))
  watch(visible, (now) => {
    hideOthers()
    if (now) show(shownPlace[shop.value!.store] !== now)
  })
  watch(inside, (_, before) => {
    if (before && shownPlace[before]) leave(before)
  })
  watch(area, (now) => {
    if (visible.value && now) backend.resizeShop(shop.value!.store, now).catch(fail)
  })
  watch(place, refreshVisited)
  watch([place, online, connected], prepare)
  watch(online, (now) => {
    if (now && page.value?.loading) step('reload')
  })
  return onShop((update) => {
    if (update.event === 'library') place.value = update.store
    else if (update.event === 'moved') follow(update.store, update.section)
    else if (update.event === 'download') say("Store pages can't download files here. Install your games from the Library.")
    else {
      pages.value[update.store] = { host: update.host, loading: update.event === 'loading' }
      if (update.event === 'loaded' && shopAt(visible.value ?? '')?.store !== update.store) backend.hideShop(update.store).catch(fail)
    }
  })
}

export const useShop = () => ({ area, page, start, step, openHome, openInBrowser })

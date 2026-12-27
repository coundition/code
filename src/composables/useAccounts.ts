import { computed, ref, watch } from 'vue'
import { backend, onSignIn } from '../lib/backend'
import { storeNames } from '../lib/stores'
import type { Connectable } from '../types/game'
import { useLibrary } from './useLibrary'
import { useNetwork } from './useNetwork'
import { useNotice } from './useNotice'

export const connectable: Connectable[] = ['epic', 'gog']

const accounts = ref<Partial<Record<Connectable, string>>>({})
const ready = ref(false)
const checking = ref<Partial<Record<Connectable, boolean>>>({})
const connected = computed(() => connectable.filter((store) => accounts.value[store]))

const { fail, say } = useNotice()
const library = useLibrary()
const { online } = useNetwork()

watch(online, (value) => {
  if (value && connected.value.length) library.refresh()
})

async function start() {
  await onSignIn((update) => {
    checking.value[update.store] = update.state === 'checking'
    if (update.state === 'failed') fail(update.error)
    if (update.state === 'connected') {
      accounts.value[update.store] = update.name
      library.refresh()
    }
  })
  accounts.value = await backend.accounts()
  ready.value = true
  if (connected.value.length) await library.start()
}

async function signOut(store: Connectable) {
  try {
    await backend.signOut(store)
    delete accounts.value[store]
    await library.reload()
    say(`${storeNames[store]} account disconnected. Installed games stay on your disk.`)
  } catch (error) {
    fail(error)
  }
}

export const useAccounts = () => ({ accounts, connected, ready, checking, start, signOut })

import { ref } from 'vue'
import { backend, onSignIn } from '../lib/backend'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'

const name = ref<string | null>(null)
const ready = ref(false)
const checking = ref(false)

const { fail, say } = useNotice()
const library = useLibrary()

async function start() {
  await onSignIn((update) => {
    checking.value = update.state === 'checking'
    if (update.state === 'failed') fail(update.error)
    if (update.state === 'connected') {
      name.value = update.name
      library.refresh()
    }
  })
  name.value = await backend.account()
  ready.value = true
  if (name.value) await library.start()
}

async function signOut() {
  try {
    await backend.signOut()
    name.value = null
    library.clear()
    say('Epic account disconnected. Installed games stay on your disk.')
  } catch (error) {
    fail(error)
  }
}

export const useAccount = () => ({ name, ready, checking, start, signOut })

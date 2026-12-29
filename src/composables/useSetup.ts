import { ref, watch } from 'vue'
import { useAccounts } from './useAccounts'

const { connected, ready } = useAccounts()
const running = ref(true)

const finish = () => (running.value = false)

watch([ready, () => connected.value.length], ([isReady, count], [wasReady]) => {
  if (!isReady) return
  if (!wasReady && count) finish()
  if (count || running.value) return
  running.value = true
})

export const useSetup = () => ({ running, finish })

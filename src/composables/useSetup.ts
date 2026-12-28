import { ref, watch } from 'vue'
import { useAccounts } from './useAccounts'

export const steps = ['welcome', 'folder', 'look', 'stores'] as const
export type Step = (typeof steps)[number]

const { connected, ready } = useAccounts()
const running = ref(true)
const step = ref<Step>(localStorage.getItem('setup') === 'done' ? 'stores' : 'welcome')

const move = (by: number) => (step.value = steps[steps.indexOf(step.value) + by])

function finish() {
  localStorage.setItem('setup', 'done')
  running.value = false
}

watch([ready, () => connected.value.length], ([isReady, count], [wasReady]) => {
  if (!isReady) return
  if (!wasReady && count) finish()
  if (count || running.value) return
  step.value = 'stores'
  running.value = true
})

export const useSetup = () => ({ running, step, move, finish })

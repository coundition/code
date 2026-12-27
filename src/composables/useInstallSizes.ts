import { ref } from 'vue'
import { backend } from '../lib/backend'
import type { InstallSize } from '../types/game'

const sizes = ref<Record<string, InstallSize>>(JSON.parse(localStorage.getItem('sizes') ?? '{}'))
const asked = new Map<string, Promise<void>>()

async function ask(id: string) {
  try {
    sizes.value[id] = await backend.installSize(id)
    localStorage.setItem('sizes', JSON.stringify(sizes.value))
  } catch (error) {
    asked.delete(id)
    throw error
  }
}

function check(id: string) {
  const answer = asked.get(id) ?? ask(id)
  asked.set(id, answer)
  return answer
}

export const useInstallSizes = () => ({ sizes, check })

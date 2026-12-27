import { ref } from 'vue'
import { backend } from '../lib/backend'
import type { About } from '../types/game'

const about = ref<Record<string, About | null>>({})
const asked = new Map<string, Promise<void>>()

async function ask(id: string) {
  try {
    about.value[id] = await backend.about(id)
  } catch (error) {
    asked.delete(id)
    throw error
  }
}

function load(id: string) {
  const answer = asked.get(id) ?? ask(id)
  asked.set(id, answer)
  return answer
}

export const useAbout = () => ({ about, load })

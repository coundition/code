import { ref, type Ref } from 'vue'

export function askOnce<T>(ask: (id: string) => Promise<T>) {
  const answers = ref({}) as Ref<Record<string, T>>
  const failed = ref<Record<string, boolean>>({})
  const asked = new Map<string, Promise<void>>()

  async function save(id: string) {
    failed.value[id] = false
    try {
      answers.value[id] = await ask(id)
    } catch (error) {
      asked.delete(id)
      failed.value[id] = true
      throw error
    }
  }

  function load(id: string) {
    const answer = asked.get(id) ?? save(id)
    asked.set(id, answer)
    return answer
  }

  return { answers, failed, load }
}

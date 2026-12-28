import { ref, type Ref } from 'vue'

export function askOnce<T>(ask: (id: string) => Promise<T>) {
  const answers = ref({}) as Ref<Record<string, T>>
  const asked = new Map<string, Promise<void>>()

  async function save(id: string) {
    try {
      answers.value[id] = await ask(id)
    } catch (error) {
      asked.delete(id)
      throw error
    }
  }

  function load(id: string) {
    const answer = asked.get(id) ?? save(id)
    asked.set(id, answer)
    return answer
  }

  return { answers, load }
}

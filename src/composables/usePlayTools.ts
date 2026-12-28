import { computed, onMounted, ref } from 'vue'
import { backend } from '../lib/backend'
import type { PlayTools } from '../types/game'
import { useNotice } from './useNotice'

export function usePlayTools() {
  const { fail } = useNotice()
  const tools = ref<PlayTools | null>(null)
  const protons = computed(() => (tools.value?.protons ?? []).map((name) => ({ value: name as string | null, label: name })))

  onMounted(() => backend.playTools().then((found) => (tools.value = found)).catch(fail))

  return { tools, protons }
}

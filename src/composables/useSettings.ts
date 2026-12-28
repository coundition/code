import { ref } from 'vue'
import { backend } from '../lib/backend'
import type { Settings } from '../types/game'
import { useNotice } from './useNotice'

const settings = ref<Settings | null>(null)
const open = ref(false)
const { fail } = useNotice()

async function load() {
  settings.value = await backend.settings()
}

async function change(part: Partial<Settings>) {
  try {
    await backend.saveSettings({ ...settings.value!, ...part })
    await load()
  } catch (error) {
    fail(error)
  }
}

export const useSettings = () => ({ settings, open, load, change })

import { ref } from 'vue'
import { open as pick } from '@tauri-apps/plugin-dialog'
import { backend } from '../lib/backend'
import type { Settings } from '../types/game'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'

const settings = ref<Settings | null>(null)
const open = ref(false)
const { fail } = useNotice()
const { reload } = useLibrary()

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

async function chooseFolder() {
  const folder = await pick({ directory: true, defaultPath: settings.value!.install_folder })
  if (!folder) return
  await change({ install_folder: folder })
  await reload()
}

export const useSettings = () => ({ settings, open, load, change, chooseFolder })

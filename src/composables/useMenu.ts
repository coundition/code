import { ref, type Component } from 'vue'

export interface MenuItem {
  label: string
  icon?: Component
  run: () => void
  keys?: string
  disabled?: boolean
  danger?: boolean
  checked?: boolean
  stay?: boolean
}

export type MenuEntry = MenuItem | 'line'

const menu = ref<{ entries: MenuEntry[]; x: number; y: number } | null>(null)

function show(entries: MenuEntry[], x: number, y: number) {
  menu.value = { entries, x, y }
}

function close() {
  menu.value = null
}

export const useMenu = () => ({ menu, show, close })

import { ref, type Component } from 'vue'

export interface MenuItem {
  label: string
  icon?: Component
  run?: () => void
  keys?: string
  disabled?: boolean
  danger?: boolean
  checked?: boolean
  stay?: boolean
  sub?: () => MenuEntry[]
}

export type MenuEntry = MenuItem | 'line'

const WIDTH = 220
const GAP = 6

const menu = ref<{ entries: MenuEntry[]; x: number; y: number } | null>(null)

function show(entries: MenuEntry[], x: number, y: number) {
  menu.value = { entries, x, y }
}

export function under(event: MouseEvent): [number, number] {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  return [box.right - WIDTH, box.bottom + GAP]
}

function close() {
  menu.value = null
}

export const useMenu = () => ({ menu, show, close })

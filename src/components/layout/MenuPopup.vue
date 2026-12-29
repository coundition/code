<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useMenu, type MenuItem } from '../../composables/useMenu'
import MenuPanel from './MenuPanel.vue'

const OPEN_DELAY = 80
const SWITCH_DELAY = 250
const PADDING = 5

const { menu, close } = useMenu()
const main = ref<InstanceType<typeof MenuPanel>>()
const side = ref<InstanceType<typeof MenuPanel>>()
const cover = ref<HTMLElement>()
const opened = ref<{ index: number; x: number; y: number; leftOf: number } | null>(null)
let timer = 0

const sideEntries = computed(() => {
  const entry = opened.value && menu.value?.entries[opened.value.index]
  return entry && entry !== 'line' ? entry.sub?.() : undefined
})

watch(menu, async (value) => {
  clearTimeout(timer)
  opened.value = null
  if (!value) return
  await nextTick()
  if (!main.value?.holdsFocus()) main.value?.focus()
})

const opener = () => cover.value?.querySelector<HTMLElement>('[aria-expanded="true"]')

function closeSide() {
  clearTimeout(timer)
  if (side.value?.holdsFocus()) opener()?.focus()
  opened.value = null
}

function openSide(index: number) {
  clearTimeout(timer)
  const entry = cover.value!.querySelector('[role="menu"]')!.children[index]!.getBoundingClientRect()
  opened.value = { index, x: entry.right + PADDING, y: entry.top - PADDING, leftOf: entry.left - PADDING }
}

function point(item: MenuItem, index: number) {
  clearTimeout(timer)
  if (opened.value?.index === index || (!item.sub && !opened.value)) return
  timer = window.setTimeout(() => (item.sub ? openSide(index) : closeSide()), opened.value ? SWITCH_DELAY : OPEN_DELAY)
}

async function choose(item: MenuItem, index: number, event: MouseEvent) {
  if (item.sub) {
    openSide(index)
    if (event.detail) return
    await nextTick()
    side.value?.focusFirst()
    return
  }
  if (!item.stay) close()
  item.run?.()
}

const keepSide = () => clearTimeout(timer)

function enterSide() {
  const target = document.activeElement
  if (target?.getAttribute('aria-haspopup') === 'menu') (target as HTMLElement).click()
}
</script>

<template>
  <div v-if="menu" ref="cover" class="cover" @pointerdown.self="close" @contextmenu.self.prevent="close">
    <MenuPanel
      ref="main"
      :entries="menu.entries"
      :x="menu.x"
      :y="menu.y"
      :opened="opened?.index"
      @choose="choose"
      @point="point"
      @scroll="closeSide"
      @keydown.esc.prevent="close"
      @keydown.right.prevent="enterSide"
    />
    <MenuPanel
      v-if="opened && sideEntries"
      ref="side"
      :key="opened.index"
      :entries="sideEntries"
      :x="opened.x"
      :y="opened.y"
      :left-of="opened.leftOf"
      @choose="choose"
      @pointerenter="keepSide"
      @keydown.esc.prevent="closeSide"
      @keydown.left.prevent="closeSide"
    />
  </div>
</template>

<style scoped>
.cover {
  position: fixed;
  inset: 0;
  z-index: 30;
}
</style>

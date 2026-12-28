<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { Check, ChevronRight } from '@lucide/vue'
import { useMenu, type MenuItem } from '../../composables/useMenu'
import PressArea from '../ui/PressArea.vue'

const { menu, close } = useMenu()
const box = ref<HTMLElement>()
const place = ref({ left: '0px', top: '0px' })

watch(menu, async (value) => {
  if (!value) return
  await nextTick()
  const { offsetWidth: width, offsetHeight: height } = box.value!
  place.value = {
    left: `${Math.max(4, Math.min(value.x, innerWidth - width - 4))}px`,
    top: `${Math.max(4, Math.min(value.y, innerHeight - height - 4))}px`,
  }
  if (!box.value!.contains(document.activeElement)) box.value!.focus()
})

function choose(item: MenuItem) {
  if (!item.stay) close()
  item.run()
}

function step(by: number) {
  const items = [...box.value!.querySelectorAll<HTMLButtonElement>('button:enabled')]
  const at = items.indexOf(document.activeElement as HTMLButtonElement)
  items[at < 0 && by < 0 ? items.length - 1 : (at + by + items.length) % items.length]?.focus()
}
</script>

<template>
  <div v-if="menu" class="cover" @pointerdown.self="close" @contextmenu.self.prevent="close">
    <div
      ref="box"
      class="menu"
      role="menu"
      tabindex="-1"
      :style="place"
      @keydown.esc.prevent="close"
      @keydown.down.prevent="step(1)"
      @keydown.up.prevent="step(-1)"
    >
      <template v-for="(entry, index) in menu.entries" :key="index">
        <hr v-if="entry === 'line'" />
        <PressArea v-else class="entry" role="menuitem" :aria-current="entry.checked || undefined" :disabled="entry.disabled" :class="{ danger: entry.danger }" @click="choose(entry)">
          <component :is="entry.icon" v-if="entry.icon" class="icon" :size="15" />
          <span>{{ entry.label }}</span>
          <small v-if="entry.keys">{{ entry.keys }}</small>
          <Check v-if="entry.checked" :size="14" />
          <ChevronRight v-if="entry.more" class="icon" :size="14" />
        </PressArea>
      </template>
    </div>
  </div>
</template>

<style scoped>
.cover {
  position: fixed;
  inset: 0;
  z-index: 30;
}

.menu {
  position: absolute;
  min-width: 220px;
  max-width: 320px;
  max-height: calc(100vh - 8px);
  overflow-y: auto;
  padding: 5px;
  border-radius: var(--large);
  outline: 0;
  background: var(--raised);
  box-shadow: var(--shadow);
}

.entry {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
  height: 30px;
  padding: 0 10px;
  border-radius: var(--small);
  text-align: left;
}

.entry:enabled:hover,
.entry:focus-visible {
  outline: 0;
  background: var(--on);
}

.entry:enabled:active {
  background: var(--press);
}

.entry.danger:not(:hover, :focus-visible) {
  color: var(--bad);
}

.entry:disabled {
  opacity: 0.45;
}

span {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

svg {
  flex: none;
}

.entry:not(.danger) .icon {
  color: var(--dim);
}

small {
  margin-left: 14px;
  opacity: 0.7;
}

hr {
  margin: 5px 10px;
  border: 0;
  border-top: 1px solid var(--over);
}
</style>

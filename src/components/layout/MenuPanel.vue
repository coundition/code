<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { Check, ChevronRight } from '@lucide/vue'
import type { MenuEntry, MenuItem } from '../../composables/useMenu'
import PressArea from '../ui/PressArea.vue'

const props = defineProps<{ entries: MenuEntry[]; x: number; y: number; leftOf?: number; opened?: number }>()
const emit = defineEmits<{ choose: [item: MenuItem, index: number, event: MouseEvent]; point: [item: MenuItem, index: number] }>()

const box = ref<HTMLElement>()
const place = ref({ left: '0px', top: '0px' })

function settle() {
  const { offsetWidth: width, offsetHeight: height } = box.value!
  const turned = props.leftOf !== undefined && props.x + width > innerWidth - 4
  const left = turned ? props.leftOf! - width : props.x
  place.value = {
    left: `${Math.max(4, Math.min(left, innerWidth - width - 4))}px`,
    top: `${Math.max(4, Math.min(props.y, innerHeight - height - 4))}px`,
  }
}

onMounted(settle)
watch(() => [props.entries, props.x, props.y], settle, { flush: 'post' })

const buttons = () => [...box.value!.querySelectorAll<HTMLButtonElement>('button:enabled')]

function step(by: number) {
  const items = buttons()
  const at = items.indexOf(document.activeElement as HTMLButtonElement)
  items[at < 0 && by < 0 ? items.length - 1 : (at + by + items.length) % items.length]?.focus()
}

defineExpose({
  holdsFocus: () => !!box.value?.contains(document.activeElement),
  focus: () => box.value?.focus(),
  focusFirst: () => buttons()[0]?.focus(),
})
</script>

<template>
  <div ref="box" class="menu" role="menu" tabindex="-1" :style="place" @keydown.down.prevent="step(1)" @keydown.up.prevent="step(-1)">
    <template v-for="(entry, index) in entries" :key="index">
      <hr v-if="entry === 'line'" />
      <PressArea
        v-else
        class="entry"
        role="menuitem"
        :aria-current="entry.checked || undefined"
        :aria-haspopup="entry.sub ? 'menu' : undefined"
        :aria-expanded="entry.sub ? opened === index : undefined"
        :disabled="entry.disabled"
        :class="{ danger: entry.danger }"
        @click="emit('choose', entry, index, $event)"
        @pointerenter="emit('point', entry, index)"
      >
        <component :is="entry.icon" v-if="entry.icon" class="icon" :size="15" />
        <span>{{ entry.label }}</span>
        <small v-if="entry.keys">{{ entry.keys }}</small>
        <Check v-if="entry.checked" :size="14" />
        <ChevronRight v-if="entry.sub" class="icon" :size="14" />
      </PressArea>
    </template>
  </div>
</template>

<style scoped>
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
.entry[aria-expanded='true'],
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

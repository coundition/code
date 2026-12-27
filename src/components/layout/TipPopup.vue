<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useTip } from '../../composables/useTip'

const GAP = 6

const { tip } = useTip()
const bubble = ref<HTMLElement>()
const place = ref({ left: '0px', top: '0px' })

watch(tip, async (value) => {
  await nextTick()
  if (!bubble.value || tip.value !== value) return
  if (!value) return bubble.value.hidePopover()
  bubble.value.showPopover()
  const { offsetWidth: width, offsetHeight: height } = bubble.value
  const { left, width: wide, top, bottom } = value.box
  const below = bottom + GAP + height <= innerHeight - GAP
  place.value = {
    left: `${Math.max(GAP, Math.min(left + (wide - width) / 2, innerWidth - width - GAP))}px`,
    top: `${below ? bottom + GAP : top - GAP - height}px`,
  }
})
</script>

<template>
  <div ref="bubble" class="tip" popover="manual" role="tooltip" :style="place">{{ tip?.text }}</div>
</template>

<style scoped>
.tip {
  position: fixed;
  inset: auto;
  width: max-content;
  max-width: 260px;
  margin: 0;
  padding: 5px 9px;
  border: 0;
  border-radius: var(--round);
  background: var(--over);
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.4);
  color: var(--fg);
  font-size: 12px;
  overflow-wrap: anywhere;
  pointer-events: none;
}
</style>

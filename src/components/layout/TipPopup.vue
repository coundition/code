<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { useTip } from '../../composables/useTip'
import { usePlace } from '../../composables/usePlace'

const GAP = 6
const SIDE = 208

const { tip } = useTip()
const { shop } = usePlace()
const bubble = ref<HTMLElement>()
const place = ref({ left: '0px', top: '0px' })

watch(tip, async (value) => {
  await nextTick()
  if (!bubble.value || tip.value !== value) return
  if (!value) return bubble.value.hidePopover()
  bubble.value.showPopover()
  const { offsetWidth: width, offsetHeight: height } = bubble.value
  const { left, right, width: wide, height: high, top, bottom } = value.box
  if (shop.value && value.box.x > SIDE) {
    const fits = right + GAP + width <= innerWidth - GAP
    place.value = { left: `${fits ? right + GAP : left - GAP - width}px`, top: `${top + (high - height) / 2}px` }
    return
  }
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
  box-shadow: var(--shadow-small);
  color: var(--fg);
  font-size: 12px;
  overflow-wrap: anywhere;
  pointer-events: none;
}
</style>

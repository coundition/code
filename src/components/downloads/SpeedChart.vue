<script setup lang="ts">
import { computed, ref } from 'vue'
import { SAMPLES, type Sample } from '../../composables/useDownloads'
import { bytes } from '../../lib/format'

const props = defineProps<{ samples: Sample[] }>()
const hovered = ref<number | null>(null)

const MIB = 1024 * 1024
const top = computed(() => {
  const peak = Math.max(MIB, ...props.samples.map((sample) => sample.network)) / MIB
  const unit = 10 ** Math.floor(Math.log10(peak))
  return [1, 1.2, 1.6, 2, 2.4, 3, 4, 5, 6, 7, 8, 9, 10, 12].map((step) => step * unit).find((step) => step >= peak * 1.05)! * MIB
})
const slots = computed(() => [30, 60, SAMPLES].find((count) => count >= props.samples.length)!)
const x = (index: number) => ((slots.value - props.samples.length + index) / slots.value) * 100
const height = (value: number) => (value / top.value) * 100
const point = computed(() => (hovered.value === null ? undefined : props.samples[hovered.value]))
const ago = computed(() => props.samples.length - 1 - (hovered.value ?? 0))

function hover(event: PointerEvent) {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const slot = Math.floor(((event.clientX - box.left) / box.width) * slots.value)
  const index = slot - (slots.value - props.samples.length)
  hovered.value = props.samples[index] ? index : null
}
</script>

<template>
  <div class="plot" @pointermove="hover" @pointerleave="hovered = null">
    <svg :viewBox="`0 0 ${slots} 100`" preserveAspectRatio="none" role="img" aria-label="Download speed over time">
      <rect v-for="(sample, index) in samples" :key="index" :class="{ on: index === hovered }" :x="slots - samples.length + index" :y="100 - height(sample.network)" width="0.7" :height="height(sample.network)" />
    </svg>
    <p v-if="point && hovered !== null" :class="{ flip: x(hovered) > 60 }" :style="{ left: `${x(hovered)}%` }">
      <b>{{ bytes(point.network) }}/s</b>
      <span>Disk {{ bytes(point.disk) }}/s</span>
      <span>{{ ago ? `${ago} s ago` : 'Now' }}</span>
    </p>
  </div>
</template>

<style scoped>
.plot {
  position: relative;
  height: 64px;
}

svg {
  display: block;
  width: 100%;
  height: 100%;
}

rect {
  fill: var(--over);
}

rect:last-child,
.on {
  fill: var(--load);
}

p {
  position: absolute;
  z-index: 1;
  top: 0;
  display: grid;
  margin-left: 10px;
  padding: 7px 10px;
  border-radius: var(--round);
  background: var(--raised);
  box-shadow: var(--shadow-small);
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  pointer-events: none;
}

.flip {
  margin-left: -10px;
  transform: translateX(-100%);
}

b {
  color: var(--fg);
  font-weight: 600;
}
</style>

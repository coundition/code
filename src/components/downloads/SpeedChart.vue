<script setup lang="ts">
import { computed, ref } from 'vue'
import type { Sample } from '../../composables/useDownloads'
import { curve } from '../../lib/curve'
import { bytes } from '../../lib/format'

const props = defineProps<{ samples: Sample[] }>()
const hovered = ref<number | null>(null)

const FEWEST = 11
const MIB = 1024 * 1024
const top = computed(() => {
  const peak = Math.max(MIB, ...props.samples.map((sample) => sample.network)) / MIB
  const unit = 10 ** Math.floor(Math.log10(peak))
  return [1, 1.2, 1.6, 2, 2.4, 3, 4, 5, 6, 7, 8, 9, 10, 12].map((step) => step * unit).find((step) => step >= peak * 1.05)! * MIB
})
const slots = computed(() => Math.max(FEWEST, props.samples.length))
const x = (index: number) => ((slots.value - props.samples.length + index) / (slots.value - 1)) * 100
const y = (value: number) => 100 - (value / top.value) * 100
const line = computed(() => curve(props.samples.map((sample, index) => [x(index), y(sample.network)])))
const span = computed(() => (slots.value < 120 ? `${slots.value - 1} s` : `${Math.round(slots.value / 60)} min`))
const point = computed(() => (hovered.value === null ? undefined : props.samples[hovered.value]))
const ago = computed(() => props.samples.length - 1 - (hovered.value ?? 0))

function hover(event: PointerEvent) {
  const box = (event.currentTarget as HTMLElement).getBoundingClientRect()
  const slot = Math.round(((event.clientX - box.left) / box.width) * (slots.value - 1))
  const index = slot - (slots.value - props.samples.length)
  hovered.value = props.samples[index] ? index : null
}
</script>

<template>
  <figure>
    <div class="scale" aria-hidden="true">
      <span>{{ bytes(top) }}/s</span>
      <span>0</span>
    </div>
    <div class="plot" @pointermove="hover" @pointerleave="hovered = null">
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label="Download speed over time">
        <path class="grid" d="M0 100H100" />
        <path v-if="samples.length > 1" class="area" :d="`${line}V100H${x(0)}Z`" />
        <path v-if="samples.length > 1" class="line" :d="line" />
      </svg>
      <template v-if="point && hovered !== null">
        <i class="cross" :style="{ left: `${x(hovered)}%`, top: `${y(point.network)}%` }" />
        <i class="dot" :style="{ left: `${x(hovered)}%`, top: `${y(point.network)}%` }" />
        <p :class="{ flip: x(hovered) > 60 }" :style="{ left: `${x(hovered)}%` }">
          <b>{{ bytes(point.network) }}/s</b>
          <span>Disk {{ bytes(point.disk) }}/s</span>
          <span>{{ ago ? `${ago} s ago` : 'Now' }}</span>
        </p>
      </template>
    </div>
    <figcaption><span>{{ span }} ago</span><span>Now</span></figcaption>
  </figure>
</template>

<style scoped>
figure {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 8px 12px;
  margin: 0;
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

.scale {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  min-width: 56px;
  margin: -8px 0;
  text-align: right;
}

.plot {
  position: relative;
  height: 72px;
}

svg {
  display: block;
  width: 100%;
  height: 100%;
  overflow: visible;
}

.grid {
  fill: none;
  stroke: var(--line);
  stroke-width: 1;
  vector-effect: non-scaling-stroke;
}

.area {
  fill: color-mix(in srgb, var(--load) 16%, transparent);
}

.line {
  fill: none;
  stroke: var(--load);
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2;
  vector-effect: non-scaling-stroke;
}

.cross {
  position: absolute;
  bottom: 0;
  width: 1px;
  background: color-mix(in srgb, var(--load) 40%, transparent);
}

.dot {
  position: absolute;
  width: 6px;
  height: 6px;
  margin: -3px;
  border-radius: 50%;
  background: var(--fg);
  box-shadow: 0 0 0 5px color-mix(in srgb, var(--load) 35%, transparent);
}

p {
  position: absolute;
  z-index: 1;
  bottom: calc(100% + 4px);
  display: flex;
  gap: 12px;
  margin-left: -10px;
  padding: 3px 10px;
  border-radius: var(--round);
  background: var(--raised);
  box-shadow: var(--shadow-small);
  white-space: nowrap;
  pointer-events: none;
}

.flip {
  margin-left: 10px;
  transform: translateX(-100%);
}

b {
  color: var(--fg);
  font-weight: 600;
}

figcaption {
  display: flex;
  grid-column: 2;
  justify-content: space-between;
}
</style>

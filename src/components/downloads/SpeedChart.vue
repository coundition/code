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
const x = (index: number) => ((slots.value - props.samples.length + index) / (slots.value - 1)) * 100
const y = (value: number) => 100 - (value / top.value) * 100
const line = computed(() => props.samples.map((sample, index) => `${x(index)},${y(sample.network)}`).join(' '))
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
      <span>{{ bytes(top / 2) }}/s</span>
      <span>0</span>
    </div>
    <div class="plot" @pointermove="hover" @pointerleave="hovered = null">
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label="Download speed over time">
        <path class="grid" d="M0 0H100M0 50H100M0 100H100" />
        <template v-if="samples.length > 1">
          <polygon :points="`${x(0)},100 ${line} 100,100`" />
          <polyline :points="line" />
        </template>
      </svg>
      <template v-if="point && hovered !== null">
        <i class="cross" :style="{ left: `${x(hovered)}%` }" />
        <i class="dot" :style="{ left: `${x(hovered)}%`, top: `${y(point.network)}%` }" />
        <p :class="{ flip: x(hovered) > 60 }" :style="{ left: `${x(hovered)}%` }">
          <b>{{ bytes(point.network) }}/s</b>
          <span>Disk {{ bytes(point.disk) }}/s</span>
          <span>{{ ago ? `${ago} s ago` : 'Now' }}</span>
        </p>
      </template>
    </div>
    <figcaption><span>{{ slots === 30 ? '30 s' : `${slots / 60} min` }} ago</span><span>Now</span></figcaption>
  </figure>
</template>

<style scoped>
figure {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 6px 12px;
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
  height: 132px;
}

@media (min-width: 1300px) {
  .plot {
    height: 220px;
  }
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

polygon {
  fill: var(--load);
  opacity: 0.16;
}

polyline {
  fill: none;
  stroke: var(--load);
  stroke-linejoin: round;
  stroke-width: 2;
  vector-effect: non-scaling-stroke;
}

.cross {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 1px;
  background: var(--dim);
}

.dot {
  position: absolute;
  width: 10px;
  height: 10px;
  margin: -5px;
  border: 2px solid var(--side);
  border-radius: 50%;
  background: var(--load);
}

p {
  position: absolute;
  top: 6px;
  display: grid;
  margin-left: 10px;
  padding: 7px 10px;
  border-radius: 5px;
  background: var(--raised);
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.4);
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

figcaption {
  display: flex;
  grid-column: 2;
  justify-content: space-between;
}
</style>

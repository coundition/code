<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useAccounts } from '../../composables/useAccounts'
import { useSettings } from '../../composables/useSettings'
import { steps, useSetup } from '../../composables/useSetup'
import { useView } from '../../composables/useView'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Disk } from '../../types/game'
import LogoMark from '../ui/LogoMark.vue'
import StoreIcon from '../ui/StoreIcon.vue'

const { connected } = useAccounts()
const { settings } = useSettings()
const { step } = useSetup()
const { layout } = useView()

const reached = computed(() => steps.indexOf(step.value))
const disk = ref<Disk | null>(null)
const used = computed(() => (disk.value ? `${(1 - disk.value.free / disk.value.total) * 100}%` : '0'))

watch(
  () => settings.value!.install_folder,
  async (folder) => (disk.value = await backend.diskSpace(folder).catch(() => null)),
  { immediate: true },
)
</script>

<template>
  <div class="window" aria-hidden="true">
    <aside>
      <div class="entry brand"><LogoMark />Coundition</div>
      <div v-for="width in [56, 80]" :key="width" class="entry"><i /><b :style="{ width: `${width}px` }" /></div>
      <TransitionGroup name="part">
        <div v-for="store in connected" :key="store" class="entry store"><StoreIcon :store="store" :size="16" />{{ storeNames[store] }}</div>
      </TransitionGroup>
      <Transition name="part">
        <div v-if="disk && reached >= 1" class="disk">
          <div><i :style="{ width: used }" /></div>
          {{ bytes(disk.free) }} free
        </div>
      </Transition>
    </aside>
    <Transition name="part" mode="out-in">
      <div v-if="reached >= 2" :key="layout" class="games" :class="layout">
        <i v-for="game in 64" :key="game" />
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.window {
  display: flex;
  overflow: hidden;
  margin-top: 48px;
  border-radius: var(--large) 0 0;
  background: var(--row);
  box-shadow: var(--shadow);
  animation: arrive 480ms ease-out;
}

aside {
  display: flex;
  flex: none;
  flex-direction: column;
  gap: 16px;
  width: 168px;
  padding: 24px 16px;
  background: var(--raised);
}

.entry {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 20px;
}

.entry i {
  width: 16px;
  height: 16px;
  border-radius: var(--small);
  background: var(--track-hover);
}

.entry b {
  height: 8px;
  border-radius: var(--small);
  background: var(--track-hover);
}

.store {
  font-weight: 500;
}

.brand {
  margin-bottom: 8px;
  font-weight: 600;
}

.brand svg {
  width: 20px;
}

.disk {
  margin-top: auto;
  padding-bottom: 24px;
  color: var(--dim);
  font-size: 12px;
}

.disk div {
  overflow: hidden;
  height: 6px;
  margin-bottom: 4px;
  border-radius: var(--small);
  background: var(--track-hover);
}

.disk i {
  display: block;
  height: 100%;
  background: var(--fg);
}

.games {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 12px;
  padding: 24px;
}

.games i {
  border-radius: var(--round);
  background: var(--over);
}

.covers {
  grid-template-columns: repeat(auto-fill, minmax(max(104px, 8vw), 1fr));
}

.covers i {
  aspect-ratio: 3 / 4;
}

.table i {
  height: 32px;
}

.part-enter-active {
  transition: opacity 240ms ease-out, transform 240ms ease-out;
}

.part-leave-active {
  transition: opacity 80ms;
}

.part-enter-from {
  opacity: 0;
  transform: translateY(12px);
}

.part-leave-to {
  opacity: 0;
}

@keyframes arrive {
  from {
    opacity: 0;
    transform: translateX(64px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .window {
    animation: none;
  }

  .part-enter-active,
  .part-leave-active {
    transition: none;
  }
}
</style>

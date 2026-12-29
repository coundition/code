<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { useNetwork } from '../../composables/useNetwork'
import { useNotice } from '../../composables/useNotice'
import { usePlace } from '../../composables/usePlace'
import { useShop } from '../../composables/useShop'
import { useView } from '../../composables/useView'
import BaseButton from '../ui/BaseButton.vue'

const { area } = useShop()
const { online } = useNetwork()
const { notice } = useNotice()
const { current } = usePlace()
const { open } = useView()
const room = ref<HTMLElement>()

const watcher = new ResizeObserver(() => {
  const { x, y, width, height } = room.value!.getBoundingClientRect()
  area.value = { x, y, width, height }
})

onMounted(() => watcher.observe(room.value!))
onUnmounted(() => {
  watcher.disconnect()
  area.value = null
})
</script>

<template>
  <div ref="room" class="room">
    <template v-if="!online">
      <p>You're offline. The store opens again once you're back online.</p>
      <BaseButton @click="open(current!)">Show your games</BaseButton>
    </template>
  </div>
  <div v-if="notice" class="notice" />
</template>

<style scoped>
.room {
  display: grid;
  flex: 1;
  place-content: center;
  justify-items: center;
  gap: 12px;
  min-height: 0;
  color: var(--dim);
}

.notice {
  flex: none;
  height: 96px;
}
</style>

<script setup lang="ts">
import { computed } from 'vue'
import { useUpdater } from '../../composables/useUpdater'
import SideItem from '../layout/SideItem.vue'
import LogoMark from '../ui/LogoMark.vue'

const { phase, percent, open } = useUpdater()
const labels: Partial<Record<typeof phase.value, string>> = { downloading: 'Getting the update', failed: 'Update stopped', ready: 'Update ready' }
const label = computed(() => labels[phase.value])
</script>

<template>
  <SideItem v-if="label && !open" class="update" :label="label" :current="false" @click="open = true">
    <template #icon><LogoMark /></template>
    <template #end><small v-if="phase === 'downloading' && percent">{{ Math.floor(percent) }}%</small></template>
  </SideItem>
</template>

<style scoped>
.update svg {
  width: 15px;
}

small {
  color: var(--dim);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}
</style>

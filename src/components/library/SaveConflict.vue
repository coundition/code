<script setup lang="ts">
import { ref } from 'vue'
import { Cloud, Monitor } from '@lucide/vue'
import { useSaves } from '../../composables/useSaves'
import { moment } from '../../lib/format'
import type { Game } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import PressArea from '../ui/PressArea.vue'

const props = defineProps<{ game: Game; times: { local_time: number; cloud_time: number }; play: boolean }>()
const { settle, close } = useSaves()
const keep = ref<'computer' | 'cloud'>(props.times.local_time >= props.times.cloud_time ? 'computer' : 'cloud')
const sides = [
  { id: 'computer' as const, label: 'This computer', icon: Monitor, time: props.times.local_time },
  { id: 'cloud' as const, label: 'Cloud', icon: Cloud, time: props.times.cloud_time },
]
</script>

<template>
  <ModalShell title="Which saves do you want to keep?" @close="close">
    <p>{{ game.title }} has different saves on this computer and in the cloud. Coundition backs up the ones you don't pick.</p>
    <div class="sides" role="group" aria-label="Saves">
      <PressArea v-for="side in sides" :key="side.id" class="side" :aria-pressed="side.id === keep" @click="keep = side.id">
        <component :is="side.icon" :size="16" />
        <span>{{ side.label }}</span>
        <small>{{ moment(new Date(side.time * 1000)) }}</small>
      </PressArea>
    </div>
    <template #footer>
      <BaseButton @click="close">Cancel</BaseButton>
      <BaseButton :look="play ? 'play' : 'main'" @click="settle(game, keep, play)">{{ play ? 'Keep and play' : 'Keep' }}</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
p,
small {
  color: var(--dim);
}

small {
  font-size: 12px;
}

.sides {
  display: grid;
  gap: 4px;
}

.side {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 44px;
  padding: 0 12px;
}

.side:not([aria-pressed='true'], :hover) {
  background: var(--row);
}

span {
  flex: 1;
}
</style>

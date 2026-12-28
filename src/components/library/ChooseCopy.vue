<script setup lang="ts">
import { computed, ref } from 'vue'
import { useFaces } from '../../composables/useFaces'
import { usePersonal } from '../../composables/usePersonal'
import { useView } from '../../composables/useView'
import { playTime } from '../../lib/format'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import PressArea from '../ui/PressArea.vue'
import StoreIcon from '../ui/StoreIcon.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()
const { startable } = useFaces()
const { prefer } = usePersonal()
const { begin } = useView()

const copies = computed(() => startable(props.game))
const chosenId = ref(props.game.id)
const always = ref(false)
const chosen = computed(() => copies.value.find((copy) => copy.id === chosenId.value))

function start() {
  if (!chosen.value) return
  if (always.value) prefer(props.game, chosen.value.id)
  emit('close')
  begin(chosen.value)
}
</script>

<template>
  <ModalShell :title="`${game.installed ? 'Play' : 'Install'} ${game.title}`" @close="emit('close')">
    <p>{{ game.installed ? 'You have it installed from more than one store. Which one do you want to play?' : 'You own it in more than one store. Which one do you want to install?' }}</p>
    <div class="copies" role="group" aria-label="Store">
      <PressArea v-for="copy in copies" :key="copy.id" class="copy" :aria-pressed="copy.id === chosenId" @click="chosenId = copy.id" @dblclick="start">
        <StoreIcon :store="copy.store" :size="16" />
        <span>{{ storeNames[copy.store] }}</span>
        <small v-if="copy.played">{{ playTime(copy.played.seconds) }} played</small>
      </PressArea>
    </div>
    <SwitchRow v-model="always" title="Always use this one" note="You can change it in Game settings." />
    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton :look="game.installed ? 'play' : 'main'" :disabled="!chosen" @click="start">{{ game.installed ? 'Play' : 'Install' }}</BaseButton>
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

.copies {
  display: grid;
  gap: 4px;
}

.copy {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 44px;
  padding: 0 12px;
}

.copy:not([aria-pressed='true'], :hover) {
  background: var(--row);
}

span {
  flex: 1;
}
</style>

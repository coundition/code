<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useDlc } from '../../composables/useDlc'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { bytes } from '../../lib/format'
import type { Dlc, Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()
const { dlcOf } = useDlc()
const { changeDlc } = useGameActions()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { online } = useNetwork()

const wanted = ref<Record<string, boolean>>({})
const list = computed(() => dlcOf(props.game))
const isOn = (dlc: Dlc) => wanted.value[dlc.id] ?? dlc.installed
const add = computed(() => list.value.filter((dlc) => isOn(dlc) && !dlc.installed).map(({ id }) => id))
const remove = computed(() => list.value.filter((dlc) => !isOn(dlc) && dlc.installed).map(({ id }) => id))
const busy = computed(() => !!downloads.value[props.game.id] || !!sessions.value[props.game.id])
const label = computed(() => (busy.value ? statusOf(props.game) : remove.value.length ? (add.value.length ? 'Apply' : 'Remove') : 'Install'))

function note(dlc: Dlc) {
  if (!dlc.downloadable) return 'Nothing to download'
  return dlc.size ? bytes(dlc.size) : undefined
}

function apply() {
  changeDlc(props.game, add.value, remove.value)
  emit('close')
}

watch(() => props.game.installed, (installed) => installed || emit('close'))
</script>

<template>
  <ModalShell :title="`DLC for ${game.title}`" @close="emit('close')">
    <SettingGroup class="list">
      <SwitchRow v-for="dlc in list" :key="dlc.id" :title="dlc.title" :note="note(dlc)" :model-value="dlc.downloadable ? isOn(dlc) : true" :disabled="busy || !dlc.downloadable" @update:model-value="wanted[dlc.id] = $event" />
    </SettingGroup>
    <p v-if="!online">You're offline. You can change DLC once you're back online.</p>
    <template #footer>
      <BaseButton @click="emit('close')">Cancel</BaseButton>
      <BaseButton :look="label === 'Remove' ? 'danger' : 'main'" :disabled="busy || !online || !(add.length + remove.length)" @click="apply">{{ label }}</BaseButton>
    </template>
  </ModalShell>
</template>

<style scoped>
.list {
  overflow-y: auto;
  max-height: 50vh;
  margin: 0 -12px;
  padding: 0 12px;
}

p {
  color: var(--dim);
}
</style>

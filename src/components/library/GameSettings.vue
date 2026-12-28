<script setup lang="ts">
import { computed } from 'vue'
import { useCopies } from '../../composables/useCopies'
import { usePersonal } from '../../composables/usePersonal'
import { usePlayTools } from '../../composables/usePlayTools'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import MenuPopup from '../layout/MenuPopup.vue'
import SettingGroup from '../settings/SettingGroup.vue'
import BaseButton from '../ui/BaseButton.vue'
import ModalShell from '../ui/ModalShell.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'

type Choice = string | null

const props = defineProps<{ game: Game }>()
const emit = defineEmits<{ close: [] }>()
const { copiesOf } = useCopies()
const { choicesOf, preferredOf, change, prefer } = usePersonal()
const { tools, protons } = usePlayTools()

const same = { value: null as Choice, label: 'Same as Settings' }
const switches = [same, { value: 'on' as Choice, label: 'On' }, { value: 'off' as Choice, label: 'Off' }]

const copies = computed(() => copiesOf(props.game))
const stores = computed(() => [{ value: null as Choice, label: 'Ask every time' }, ...copies.value.map((copy) => ({ value: copy.id as Choice, label: storeNames[copy.store] }))])
const versions = computed(() => [same, { value: '' as Choice, label: 'Automatic' }, ...protons.value])
const choices = computed(() => choicesOf(props.game))

const shown = (on: boolean | null | undefined): Choice => (on == null ? null : on ? 'on' : 'off')
const read = (value: Choice) => (value === null ? null : value === 'on')
</script>

<template>
  <ModalShell class="game" :title="`${game.title} settings`" @close="emit('close')">
    <SettingGroup title="Changes apply the next time you start the game.">
      <SettingRow v-if="copies.length > 1" title="Store" note="The copy that Play and Install use.">
        <SelectButton :model-value="preferredOf(game)?.id ?? null" label="Store" :choices="stores" @update:model-value="prefer(game, $event)" />
      </SettingRow>
      <SettingRow title="Proton">
        <SelectButton :model-value="choices.proton ?? null" label="Proton version" :choices="versions" @update:model-value="change(game, { proton: $event })" />
      </SettingRow>
      <template v-if="tools">
        <SettingRow title="Performance overlay" :note="tools.overlay ? undefined : 'Install MangoHud to use it.'">
          <SelectButton :model-value="shown(choices.overlay)" label="Performance overlay" :choices="switches" :disabled="!tools.overlay" @update:model-value="change(game, { overlay: read($event) })" />
        </SettingRow>
        <SettingRow title="GameMode" :note="tools.game_mode ? undefined : 'Install GameMode to use it.'">
          <SelectButton :model-value="shown(choices.game_mode)" label="GameMode" :choices="switches" :disabled="!tools.game_mode" @update:model-value="change(game, { game_mode: read($event) })" />
        </SettingRow>
      </template>
    </SettingGroup>
    <template #footer><BaseButton @click="emit('close')">Done</BaseButton></template>
    <MenuPopup />
  </ModalShell>
</template>

<style scoped>
.game {
  width: 480px;
}
</style>

<script setup lang="ts">
import { computed } from 'vue'
import { usePersonal } from '../../composables/usePersonal'
import { usePlayTools } from '../../composables/usePlayTools'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'

type Choice = string | null

const props = defineProps<{ game: Game }>()
const { choicesOf, change } = usePersonal()
const { tools, protons } = usePlayTools()

const same = { value: null as Choice, label: 'Same as Settings' }
const switches = [same, { value: 'on' as Choice, label: 'On' }, { value: 'off' as Choice, label: 'Off' }]
const versions = computed(() => [same, { value: '' as Choice, label: 'Automatic' }, ...protons.value])
const choices = computed(() => choicesOf(props.game))

const shown = (on: boolean | null | undefined): Choice => (on == null ? null : on ? 'on' : 'off')
const read = (value: Choice) => (value === null ? null : value === 'on')
</script>

<template>
  <SettingGroup title="Changes apply the next time you start the game.">
    <SettingRow title="Proton">
      <SelectButton :model-value="choices.proton ?? null" label="Proton version" :choices="versions" @update:model-value="change(game, { proton: $event })" />
    </SettingRow>
    <template v-if="tools">
      <SettingRow title="Performance overlay" :note="tools.overlay ? 'Shows FPS, temperatures, and load while you play.' : 'Install MangoHud to use it.'">
        <SelectButton :model-value="shown(choices.overlay)" label="Performance overlay" :choices="switches" :disabled="!tools.overlay" @update:model-value="change(game, { overlay: read($event) })" />
      </SettingRow>
      <SettingRow title="GameMode" :note="tools.game_mode ? 'Your system puts the game first while it runs.' : 'Install GameMode to use it.'">
        <SelectButton :model-value="shown(choices.game_mode)" label="GameMode" :choices="switches" :disabled="!tools.game_mode" @update:model-value="change(game, { game_mode: read($event) })" />
      </SettingRow>
    </template>
  </SettingGroup>
</template>

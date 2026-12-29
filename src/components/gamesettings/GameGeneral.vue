<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue'
import { useCopies } from '../../composables/useCopies'
import { usePersonal } from '../../composables/usePersonal'
import { usePlayTools } from '../../composables/usePlayTools'
import { useSettings } from '../../composables/useSettings'
import { storeNames } from '../../lib/stores'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const { copiesOf } = useCopies()
const { choicesOf, preferredOf, change, prefer } = usePersonal()
const { settings } = useSettings()
const { tools } = usePlayTools()

const choices = computed(() => choicesOf(props.game))
const copies = computed(() => copiesOf(props.game))
const stores = computed(() => [
  { value: null as string | null, label: 'Ask every time' },
  ...copies.value.map((copy) => ({ value: copy.id as string | null, label: storeNames[copy.store] })),
])
const options = ref(choices.value.launch_options ?? '')

function setTool(tool: 'overlay' | 'game_mode', on: boolean) {
  change(props.game, { [tool]: on === settings.value![tool] ? null : on })
}

function saveOptions() {
  const text = options.value.trim()
  if (text !== (choices.value.launch_options ?? '')) change(props.game, { launch_options: text })
}

onBeforeUnmount(saveOptions)
</script>

<template>
  <SettingGroup>
    <SettingRow v-if="copies.length > 1" title="Play and install from">
      <SelectButton :model-value="preferredOf(game)?.id ?? null" label="Store" :choices="stores" @update:model-value="prefer(game, $event)" />
    </SettingRow>
    <template v-if="tools">
      <SwitchRow title="Performance overlay" :note="tools.overlay ? undefined : 'Install MangoHud to use it.'" :model-value="choices.overlay ?? settings!.overlay" :disabled="!tools.overlay" @update:model-value="setTool('overlay', $event)" />
      <SwitchRow title="GameMode" :note="tools.game_mode ? undefined : 'Install GameMode to use it.'" :model-value="choices.game_mode ?? settings!.game_mode" :disabled="!tools.game_mode" @update:model-value="setTool('game_mode', $event)" />
    </template>
    <SwitchRow title="Update automatically" :model-value="!!choices.auto_update" @update:model-value="change(game, { auto_update: $event })" />
  </SettingGroup>
  <SettingGroup title="Launch options">
    <input v-model="options" class="input" aria-label="Launch options" placeholder="-windowed or MANGOHUD=1 %command%" autocomplete="off" spellcheck="false" @change="saveOptions" />
  </SettingGroup>
</template>

<style scoped>
.input {
  width: auto;
  margin: 0 12px !important;
}

.input:hover {
  background: var(--raised);
}
</style>

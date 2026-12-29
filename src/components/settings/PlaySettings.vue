<script setup lang="ts">
import { computed } from 'vue'
import { usePlayTools } from '../../composables/usePlayTools'
import { useSettings } from '../../composables/useSettings'
import SelectButton from '../ui/SelectButton.vue'
import SwitchRow from '../ui/SwitchRow.vue'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const { tools, protons } = usePlayTools()

const choices = computed(() => [{ value: null as string | null, label: 'Automatic' }, ...protons.value])
</script>

<template>
  <SettingGroup title="Changes apply the next time you start a game.">
    <SettingRow title="Proton" note="Automatic uses the latest UMU-Proton.">
      <SelectButton :model-value="settings!.proton" label="Proton version" :choices="choices" @update:model-value="change({ proton: $event })" />
    </SettingRow>
    <template v-if="tools">
      <SwitchRow title="Performance overlay" :note="tools.overlay ? 'Shows FPS, temperatures, and load while you play.' : 'Install MangoHud to see FPS, temperatures, and load while you play.'" :model-value="settings!.overlay" :disabled="!tools.overlay" @update:model-value="change({ overlay: $event })" />
      <SwitchRow title="GameMode" :note="tools.game_mode ? 'Your system puts the game first while it runs.' : 'Install GameMode to put the game first while it runs.'" :model-value="settings!.game_mode" :disabled="!tools.game_mode" @update:model-value="change({ game_mode: $event })" />
    </template>
    <SwitchRow title="Minimize while playing" note="The window comes back when you close the game." :model-value="settings!.minimize_while_playing" @update:model-value="change({ minimize_while_playing: $event })" />
  </SettingGroup>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import type { PlayTools } from '../../types/game'
import SelectButton from '../ui/SelectButton.vue'
import SwitchRow from '../ui/SwitchRow.vue'
import SettingRow from '../ui/SettingRow.vue'
import SettingGroup from './SettingGroup.vue'

const { settings, change } = useSettings()
const { fail } = useNotice()
const tools = ref<PlayTools | null>(null)

const protons = computed(() => [
  { value: null as string | null, label: 'Automatic' },
  ...(tools.value?.protons ?? []).map((name) => ({ value: name as string | null, label: name })),
])

onMounted(() => backend.playTools().then((found) => (tools.value = found)).catch(fail))
</script>

<template>
  <SettingGroup title="Starting games" note="Changes apply the next time you start a game.">
    <SettingRow title="Proton" note="Automatic uses the latest UMU-Proton.">
      <SelectButton :model-value="settings!.proton" label="Proton version" :choices="protons" @update:model-value="change({ proton: $event })" />
    </SettingRow>
    <template v-if="tools">
      <SwitchRow title="Performance overlay" :note="tools.overlay ? 'Shows FPS, temperatures, and load while you play.' : 'Install MangoHud to see FPS, temperatures, and load while you play.'" :model-value="settings!.overlay" :disabled="!tools.overlay" @update:model-value="change({ overlay: $event })" />
      <SwitchRow title="GameMode" :note="tools.game_mode ? 'Your system puts the game first while it runs.' : 'Install GameMode to put the game first while it runs.'" :model-value="settings!.game_mode" :disabled="!tools.game_mode" @update:model-value="change({ game_mode: $event })" />
    </template>
  </SettingGroup>
</template>

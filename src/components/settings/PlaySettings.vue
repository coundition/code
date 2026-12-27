<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import type { PlayTools } from '../../types/game'
import SelectButton from '../ui/SelectButton.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'
import SettingRow from './SettingRow.vue'
import SettingsSection from './SettingsSection.vue'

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
  <SettingsSection title="Playing">
    <SettingRow title="Proton" note="Runs Windows games on Linux. Automatic uses the latest UMU-Proton. Versions in Steam's compatibilitytools.d folder show up here too.">
      <SelectButton :model-value="settings!.proton" label="Proton version" :choices="protons" @update:model-value="change({ proton: $event })" />
    </SettingRow>
    <template v-if="tools">
      <SettingRow beside title="Performance overlay" :note="tools.overlay ? 'FPS, temperatures, and load on top of the game.' : 'Install MangoHud to see FPS, temperatures, and load while you play.'">
        <ToggleSwitch :model-value="settings!.overlay" label="Performance overlay" :disabled="!tools.overlay" @update:model-value="change({ overlay: $event })" />
      </SettingRow>
      <SettingRow beside title="GameMode" :note="tools.game_mode ? 'Your system puts the game first while it runs.' : 'Install GameMode to put the game first while it runs.'">
        <ToggleSwitch :model-value="settings!.game_mode" label="GameMode" :disabled="!tools.game_mode" @update:model-value="change({ game_mode: $event })" />
      </SettingRow>
    </template>
    <p>Changes apply the next time you start a game.</p>
  </SettingsSection>
</template>

<style scoped>
p {
  color: var(--dim);
}
</style>

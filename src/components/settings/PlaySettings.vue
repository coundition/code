<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import type { PlayTools } from '../../types/game'
import SelectButton from '../ui/SelectButton.vue'
import ToggleSwitch from '../ui/ToggleSwitch.vue'
import SettingRow from './SettingRow.vue'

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
  <section>
    <h2>Proton</h2>
    <div class="card">
      <SettingRow title="Proton version" note="Proton runs Windows games on Linux. Automatic keeps UMU-Proton up to date. The list shows the versions in Steam's compatibilitytools.d folder.">
        <SelectButton :model-value="settings!.proton" label="Proton version" :choices="protons" @update:model-value="change({ proton: $event })" />
      </SettingRow>
    </div>
  </section>
  <section v-if="tools">
    <h2>While playing</h2>
    <div class="card">
      <SettingRow title="Performance overlay" :note="tools.overlay ? 'Shows FPS, temperatures, and load over the game with MangoHud.' : 'Install MangoHud to show FPS, temperatures, and load over the game.'">
        <ToggleSwitch :model-value="settings!.overlay" label="Performance overlay" :disabled="!tools.overlay" @update:model-value="change({ overlay: $event })" />
      </SettingRow>
      <SettingRow title="GameMode" :note="tools.game_mode ? 'Asks the system to favour the game while it runs.' : 'Install GameMode to have the system favour the game while it runs.'">
        <ToggleSwitch :model-value="settings!.game_mode" label="GameMode" :disabled="!tools.game_mode" @update:model-value="change({ game_mode: $event })" />
      </SettingRow>
    </div>
    <p class="hint">These settings apply to every game, from its next start.</p>
  </section>
</template>

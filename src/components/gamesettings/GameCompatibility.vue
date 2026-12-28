<script setup lang="ts">
import { computed } from 'vue'
import { usePersonal } from '../../composables/usePersonal'
import { usePlayTools } from '../../composables/usePlayTools'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import SelectButton from '../ui/SelectButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const { choicesOf, change } = usePersonal()
const { protons } = usePlayTools()

const choices = computed(() => choicesOf(props.game))
const versions = computed(() => [{ value: null as string | null, label: 'Same as Settings' }, { value: '' as string | null, label: 'Automatic' }, ...protons.value])
</script>

<template>
  <SettingGroup>
    <SettingRow title="Proton">
      <SelectButton :model-value="choices.proton ?? null" label="Proton version" :choices="versions" @update:model-value="change(game, { proton: $event })" />
    </SettingRow>
    <SwitchRow title="Use OpenGL" note="Slower. Try it if the game stays black or your graphics card has no Vulkan." :model-value="!!choices.opengl" @update:model-value="change(game, { opengl: $event })" />
  </SettingGroup>
</template>

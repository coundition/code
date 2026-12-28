<script setup lang="ts">
import { useGameActions } from '../../composables/useGameActions'
import { bytes } from '../../lib/format'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import BaseButton from '../ui/BaseButton.vue'
import SettingRow from '../ui/SettingRow.vue'

defineProps<{ game: Game }>()
const { openFolder, openPrefix, openLog } = useGameActions()
</script>

<template>
  <SettingGroup v-if="game.installed">
    <SettingRow title="Game folder" :note="game.installed.folder">
      <span>{{ bytes(game.installed.size) }}</span>
      <BaseButton @click="openFolder(game)">Open</BaseButton>
    </SettingRow>
    <SettingRow title="Proton folder" note="Windows files this game needs, sometimes with your saves."><BaseButton @click="openPrefix(game)">Open</BaseButton></SettingRow>
    <SettingRow title="Log"><BaseButton @click="openLog(game)">Open</BaseButton></SettingRow>
  </SettingGroup>
</template>

<style scoped>
span {
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}
</style>

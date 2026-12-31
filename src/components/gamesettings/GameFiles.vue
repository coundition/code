<script setup lang="ts">
import { computed } from 'vue'
import { useDownloads } from '../../composables/useDownloads'
import { useGameActions } from '../../composables/useGameActions'
import { useNetwork } from '../../composables/useNetwork'
import { useSessions } from '../../composables/useSessions'
import { statusOf } from '../../composables/useStatus'
import { bytes } from '../../lib/format'
import type { Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import BaseButton from '../ui/BaseButton.vue'
import SettingRow from '../ui/SettingRow.vue'

const props = defineProps<{ game: Game }>()
const { openFolder, openPrefix, openLog, repair, removing } = useGameActions()
const { downloads } = useDownloads()
const { sessions } = useSessions()
const { online } = useNetwork()
const busy = computed(() => !!downloads.value[props.game.id] || !!sessions.value[props.game.id] || removing.value.includes(props.game.id))
</script>

<template>
  <SettingGroup v-if="game.installed">
    <SettingRow title="Game folder" :note="game.installed.folder">
      <span>{{ bytes(game.installed.size) }}</span>
      <BaseButton @click="openFolder(game)">Open</BaseButton>
    </SettingRow>
    <SettingRow title="Proton folder" note="Windows files this game needs, sometimes with your saves."><BaseButton @click="openPrefix(game)">Open</BaseButton></SettingRow>
    <SettingRow title="Repair files" note="Checks every file and downloads the broken ones again."><BaseButton :disabled="busy || !online" @click="repair(game)">{{ busy ? statusOf(game) : 'Repair' }}</BaseButton></SettingRow>
    <SettingRow title="Log"><BaseButton @click="openLog(game)">Open</BaseButton></SettingRow>
  </SettingGroup>
</template>

<style scoped>
span {
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}
</style>

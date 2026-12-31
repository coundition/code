<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useNotice } from '../../composables/useNotice'
import { usePersonal } from '../../composables/usePersonal'
import { useSessions } from '../../composables/useSessions'
import { useSettings } from '../../composables/useSettings'
import { backend } from '../../lib/backend'
import { bytes, moment } from '../../lib/format'
import type { Backup, Game } from '../../types/game'
import SettingGroup from '../settings/SettingGroup.vue'
import BaseButton from '../ui/BaseButton.vue'
import SettingRow from '../ui/SettingRow.vue'
import SwitchRow from '../ui/SwitchRow.vue'

const props = defineProps<{ game: Game }>()
const { choicesOf, change } = usePersonal()
const { settings } = useSettings()
const { sessions } = useSessions()
const { say, fail } = useNotice()
const backups = ref<Backup[]>([])
const cloud = computed(() => choicesOf(props.game).cloud_saves ?? settings.value!.cloud_saves)
const busy = computed(() => !!sessions.value[props.game.id])

async function load() {
  backups.value = await backend.backups(props.game.id)
}

function dateOf(name: string) {
  const [year, month, date, hour, minute] = name.split(/\D+/).map(Number)
  return moment(new Date(year, month - 1, date, hour, minute))
}

function note({ name, size }: Backup) {
  const kind = name.includes(' manual') ? ', made by you' : name.includes(' cloud') ? ', from the cloud' : ''
  return bytes(size) + kind
}

async function backUp() {
  try {
    say((await backend.backUp(props.game.id)) ? 'Saves backed up' : 'No saves found yet')
    await load()
  } catch (error) {
    fail(error)
  }
}

async function restore(backup: Backup) {
  try {
    await backend.restore(props.game.id, backup.name)
    say('Saves restored. The ones you had are in the list too.')
    await load()
  } catch (error) {
    fail(error)
  }
}

onMounted(() => load().catch(fail))
</script>

<template>
  <SettingGroup>
    <SwitchRow title="Cloud saves" note="Only in games that support it." :model-value="cloud" @update:model-value="change(game, { cloud_saves: $event === settings!.cloud_saves ? null : $event })" />
    <SettingRow title="Backups" :note="backups.length ? undefined : 'None yet.'">
      <BaseButton v-if="backups.length" @click="backend.openBackups(game.id).catch(fail)">Open folder</BaseButton>
      <BaseButton :disabled="busy" @click="backUp">Back up now</BaseButton>
    </SettingRow>
  </SettingGroup>
  <SettingGroup v-if="backups.length">
    <SettingRow v-for="backup in backups" :key="backup.name" :title="dateOf(backup.name)" :note="note(backup)">
      <BaseButton :disabled="busy" @click="restore(backup)">Restore</BaseButton>
    </SettingRow>
  </SettingGroup>
</template>

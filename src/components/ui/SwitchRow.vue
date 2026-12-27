<script setup lang="ts">
import SettingRow from './SettingRow.vue'
import ToggleSwitch from './ToggleSwitch.vue'

defineProps<{ title: string; note?: string; disabled?: boolean }>()
const on = defineModel<boolean>({ required: true })
</script>

<template>
  <SettingRow :title="title" :note="note"><ToggleSwitch v-model="on" :label="title" :disabled="disabled" /></SettingRow>
</template>

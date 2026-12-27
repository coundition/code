<script setup lang="ts" generic="T extends string | null">
import { ChevronDown } from '@lucide/vue'
import { openChoiceMenu } from '../../lib/listMenus'
import BaseButton from './BaseButton.vue'

defineProps<{ label: string; choices: { value: T; label: string }[] }>()
const chosen = defineModel<T>({ required: true })
</script>

<template>
  <BaseButton aria-haspopup="menu" :aria-label="label" @click="openChoiceMenu($event, choices, chosen, (value) => (chosen = value))">
    {{ choices.find((choice) => choice.value === chosen)?.label ?? chosen }} <ChevronDown :size="14" />
  </BaseButton>
</template>

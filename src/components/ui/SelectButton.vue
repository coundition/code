<script setup lang="ts" generic="T extends string | null">
import { ChevronDown } from '@lucide/vue'
import { openChoiceMenu } from '../../lib/menus'

defineProps<{ label: string; choices: { value: T; label: string }[] }>()
const chosen = defineModel<T>({ required: true })
</script>

<template>
  <button class="btn" aria-haspopup="menu" :aria-label="label" @click="openChoiceMenu($event, choices, chosen, (value) => (chosen = value))">
    {{ choices.find((choice) => choice.value === chosen)?.label ?? chosen }} <ChevronDown :size="14" />
  </button>
</template>

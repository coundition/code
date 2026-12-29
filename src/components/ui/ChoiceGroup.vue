<script setup lang="ts" generic="T extends string | number">
defineProps<{ label: string; choices: { value: T; label: string }[] }>()
const chosen = defineModel<T>({ required: true })
</script>

<template>
  <div class="choice" role="group" :aria-label="label">
    <button v-for="choice in choices" :key="choice.value" :aria-pressed="chosen === choice.value" @click="chosen = choice.value">
      {{ choice.label }}
    </button>
  </div>
</template>

<style scoped>
.choice {
  display: flex;
  flex: none;
  gap: 16px;
}

button {
  height: 32px;
  padding: 0;
  color: var(--dim);
}

button:hover {
  color: var(--fg);
}

button:active {
  color: var(--faint);
}

[aria-pressed='true'],
[aria-pressed='true']:hover {
  box-shadow: inset 0 -2px var(--light);
  color: var(--fg);
}
</style>

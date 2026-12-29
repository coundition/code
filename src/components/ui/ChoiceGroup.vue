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
  padding: 3px;
  border-radius: var(--round);
  background: var(--side);
}

button {
  height: 26px;
  padding: 0 11px;
  border-radius: var(--small);
  color: var(--dim);
}

button:hover {
  background: var(--hover);
  color: var(--fg);
}

button:active {
  background: var(--press);
}

[aria-pressed='true'],
[aria-pressed='true']:hover {
  background: var(--over);
  color: var(--fg);
}
</style>

<script setup lang="ts">
defineProps<{ title: string; note?: string; beside?: boolean }>()
</script>

<template>
  <div class="setting">
    <h3>{{ title }}</h3>
    <div class="value" :class="{ beside }">
      <div class="control"><slot /></div>
      <p v-if="note">{{ note }}</p>
    </div>
  </div>
</template>

<style scoped>
.setting {
  display: grid;
  grid-template-columns: 164px minmax(0, 1fr);
  gap: 16px;
}

h3 {
  margin: 0;
  padding: 6px 0;
  color: var(--dim);
  font-size: inherit;
  font-weight: 400;
}

.control {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  min-height: 32px;
}

p {
  max-width: 56ch;
  padding: 2px 0 4px;
  color: var(--dim);
  text-wrap: pretty;
}

.beside {
  display: flex;
  align-items: flex-start;
  gap: 12px;
}

.beside .control {
  flex: none;
}

.beside p {
  padding: 6px 0;
}
</style>

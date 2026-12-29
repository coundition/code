<script setup lang="ts">
defineProps<{ title: string; note?: string }>()
</script>

<template>
  <div class="setting">
    <h3>{{ title }}</h3>
    <div>
      <slot />
      <p v-if="note">{{ note }}</p>
    </div>
  </div>
</template>

<style scoped>
.setting {
  display: grid;
  grid-template-columns: 184px minmax(0, 1fr);
  align-items: center;
  gap: 24px;
}

h3 {
  margin: 0;
  color: var(--dim);
  font-size: inherit;
  font-weight: 400;
}

div > div {
  display: flex;
  align-items: center;
  gap: 12px;
}

p {
  min-width: 0;
  color: var(--dim);
  overflow-wrap: anywhere;
}
</style>

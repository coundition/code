<script setup lang="ts">
defineProps<{ title: string; note?: string }>()
</script>

<template>
  <div class="setting">
    <div>
      <h3>{{ title }}</h3>
      <p v-if="note">{{ note }}</p>
    </div>
    <slot />
  </div>
</template>

<style scoped>
.setting {
  display: flex;
  align-items: center;
  gap: 24px;
  min-height: 34px;
}

.setting > div:first-child {
  flex: 1;
  min-width: 0;
}

h3 {
  margin: 0;
  font-size: inherit;
  font-weight: 500;
}

p {
  color: var(--dim);
  overflow-wrap: anywhere;
}
</style>

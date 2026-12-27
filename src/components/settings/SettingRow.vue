<script setup lang="ts">
defineProps<{ title: string; note?: string }>()
</script>

<template>
  <div class="setting">
    <span v-if="$slots.icon" class="icon"><slot name="icon" /></span>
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
  gap: 8px;
  min-height: 64px;
  padding: 12px 16px;
}

.setting + .setting {
  border-top: 1px solid var(--line);
}

.icon {
  display: grid;
  flex: none;
  place-items: center;
  width: 36px;
  height: 36px;
  margin-right: 6px;
  border-radius: 6px;
  background: var(--raised);
}

div > div {
  flex: 1;
  min-width: 0;
}

h3 {
  margin: 0;
  font-size: 13px;
  font-weight: 500;
}

p {
  color: var(--dim);
  overflow-wrap: anywhere;
}
</style>

<script setup lang="ts">
defineProps<{ title: string; note?: string; dense?: boolean }>()
</script>

<template>
  <section :class="{ dense }">
    <header>
      <h2>{{ title }}</h2>
      <p v-if="note">{{ note }}</p>
    </header>
    <div class="rows"><slot /></div>
  </section>
</template>

<style scoped>
section {
  display: grid;
  grid-template-columns: minmax(160px, 240px) minmax(0, 1fr);
  gap: 24px;
}

header {
  padding-top: 16px;
}

.dense header {
  padding-top: 10px;
}

h2 {
  font-size: 13px;
}

p {
  margin-top: 2px;
  color: var(--dim);
}

.rows {
  display: grid;
  gap: 2px;
  overflow: hidden;
  border-radius: var(--large);
}

.rows > :slotted(*) {
  min-height: 56px;
  margin: 0;
  padding: 12px 16px;
  background: var(--side);
}

.dense .rows > :slotted(*) {
  min-height: 40px;
  padding-block: 4px;
}

.rows :deep(.choice) {
  background: var(--bg);
}

@container (max-width: 680px) {
  section {
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }

  header,
  .dense header {
    padding-top: 0;
  }
}
</style>

<script setup lang="ts">
defineProps<{ title?: string; tiles?: boolean; dense?: boolean }>()
</script>

<template>
  <section>
    <h3 v-if="title">{{ title }}</h3>
    <div :class="[tiles ? 'tiles' : 'rows', { dense }]"><slot /></div>
  </section>
</template>

<style scoped>
h3 {
  margin: 0 0 8px;
  color: var(--dim);
  font-size: 13px;
  font-weight: 500;
}

.rows {
  display: grid;
  margin: 0 -12px;
}

.tiles {
  display: grid;
  grid-auto-columns: minmax(0, 1fr);
  grid-auto-flow: column;
  gap: 8px;
}

.rows > :slotted(*) {
  margin: 0;
  padding: 10px 12px;
  border-radius: var(--round);
}

.rows:not(.dense) > :slotted(*) {
  min-height: 52px;
}

.dense > :slotted(*) {
  min-height: 32px;
  padding-block: 2px;
}
</style>

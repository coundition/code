<script setup lang="ts">
import { computed } from 'vue'
import { readNotes } from '../../lib/notes'

const props = defineProps<{ notes: string }>()
const blocks = computed(() => readNotes(props.notes))
</script>

<template>
  <div v-if="blocks.length" class="notes">
    <template v-for="({ kind, text }, index) in blocks" :key="index">
      <h3 v-if="kind === 'heading'">{{ text }}</h3>
      <p v-else :class="kind">{{ text }}</p>
    </template>
  </div>
</template>

<style scoped>
.notes {
  display: grid;
  gap: 6px;
  overflow-y: auto;
  max-height: min(280px, 100vh - 320px);
  user-select: text;
}

h3 {
  margin: 0;
  font-size: inherit;
  font-weight: 600;
}

p + h3 {
  margin-top: 10px;
}

p {
  color: var(--dim);
  overflow-wrap: anywhere;
}

.item {
  position: relative;
  padding-left: 14px;
}

.item::before {
  position: absolute;
  left: 2px;
  content: '•';
}
</style>

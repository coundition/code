<script setup lang="ts">
defineProps<{ title: string }>()
</script>

<template>
  <section>
    <h2>{{ title }}</h2>
    <div><slot /></div>
  </section>
</template>

<style scoped>
section {
  display: grid;
  grid-template-columns: 116px minmax(0, 1fr);
  align-items: start;
  gap: 14px 20px;
}

h2 {
  position: sticky;
  top: 0;
  line-height: 32px;
}

div {
  display: grid;
  gap: 10px;
}

@media (min-width: 1300px) {
  section {
    grid-template-columns: minmax(0, 1fr);
  }

  h2 {
    position: static;
  }
}
</style>

<template>
  <button type="button" class="text"><slot /></button>
</template>

<style scoped>
.text {
  display: block;
  overflow: hidden;
  max-width: 100%;
  padding: 0;
  font-weight: inherit;
  text-align: left;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.text:hover {
  text-decoration: underline;
}

.text:active {
  color: var(--dim);
}
</style>

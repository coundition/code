<template>
  <button type="button" class="area"><slot /></button>
</template>

<style scoped>
.area {
  padding: 0;
  border-radius: var(--round);
  text-align: left;
}

.area:enabled:hover {
  background: var(--hover);
}

.area:enabled:active {
  background: var(--press);
}

.area:enabled[aria-current],
.area:enabled[aria-pressed='true'] {
  background: var(--on);
}
</style>

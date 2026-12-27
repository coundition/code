<template>
  <span><slot /></span>
</template>

<style scoped>
span {
  background: linear-gradient(100deg, var(--faint) 35%, var(--fg) 50%, var(--faint) 65%) 100% 0 / 300% 100%;
  background-clip: text;
  color: transparent;
  animation: sweep 1.6s steps(32) infinite;
}

@keyframes sweep {
  to {
    background-position: 0 0;
  }
}
</style>

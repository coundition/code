<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Minus, Square, X } from '@lucide/vue'

const current = getCurrentWindow()
</script>

<template>
  <div class="controls">
    <button v-tip aria-label="Minimize" @click="current.minimize()"><Minus :size="15" /></button>
    <button v-tip aria-label="Maximize" @click="current.toggleMaximize()"><Square :size="12" /></button>
    <button v-tip class="close" aria-label="Close" @click="current.close()"><X :size="16" /></button>
  </div>
</template>

<style scoped>
.controls {
  display: flex;
  flex: none;
}

button {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border-radius: var(--round);
  color: var(--dim);
}

button:hover {
  background: var(--on);
  color: var(--fg);
}

button:active {
  background: var(--press);
}

.close:hover {
  background: var(--danger);
  color: #fff;
}

.close:active {
  background: var(--danger-press);
}
</style>

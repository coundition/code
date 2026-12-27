<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Minus, Square, X } from '@lucide/vue'
import IconButton from '../ui/IconButton.vue'

const current = getCurrentWindow()
</script>

<template>
  <div class="controls">
    <IconButton label="Minimize" :icon="Minus" :size="15" @click="current.minimize()" />
    <IconButton label="Maximize" :icon="Square" :size="12" @click="current.toggleMaximize()" />
    <IconButton danger label="Close" :icon="X" :size="16" @click="current.close()" />
  </div>
</template>

<style scoped>
.controls {
  display: flex;
  flex: none;
}
</style>

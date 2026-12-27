<script setup lang="ts">
import { shortcuts } from '../../lib/menus'
import SettingRow from './SettingRow.vue'
</script>

<template>
  <section>
    <h2>Keyboard shortcuts</h2>
    <div class="card">
      <SettingRow v-for="shortcut in shortcuts" :key="shortcut.key" class="short" :title="shortcut.label">
        <kbd>Ctrl</kbd><kbd>{{ shortcut.key.toUpperCase() }}</kbd>
      </SettingRow>
      <SettingRow class="short" title="Move between games"><kbd>Arrow keys</kbd></SettingRow>
      <SettingRow class="short" title="Play or install the selected game"><kbd>Enter</kbd></SettingRow>
    </div>
  </section>
</template>

<style scoped>
.short {
  min-height: 44px;
  padding-block: 8px;
}

kbd {
  min-width: 26px;
  padding: 3px 8px;
  border-radius: 4px;
  background: var(--raised);
  color: var(--fg);
  font: inherit;
  font-size: 12px;
  text-align: center;
}
</style>

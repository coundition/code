<script setup lang="ts">
import { computed, ref, type Component } from 'vue'
import { X } from '@lucide/vue'
import type { Game } from '../../types/game'
import { sized } from '../../lib/format'
import InfoBar from '../layout/InfoBar.vue'
import MenuPopup from '../layout/MenuPopup.vue'
import SideItem from '../layout/SideItem.vue'
import IconButton from '../ui/IconButton.vue'
import ModalShell from '../ui/ModalShell.vue'

export interface SettingsPage {
  label: string
  icon: Component
  page: Component
}

const props = defineProps<{ title: string; groups: { title?: string; pages: SettingsPage[] }[]; ready: boolean; game?: Game }>()
const emit = defineEmits<{ close: [] }>()
const pages = computed(() => props.groups.flatMap((group) => group.pages))
const chosen = ref('')
const current = computed(() => pages.value.find((entry) => entry.label === chosen.value) ?? pages.value[0])
</script>

<template>
  <ModalShell class="settings" :class="{ game }" :title="title" wide @close="emit('close')">
    <template #header>
      <aside>
        <img v-if="game?.cover" :src="sized(game.cover, 360)" alt="" draggable="false" />
        <h1 data-tauri-drag-region>{{ title }}</h1>
        <nav v-for="(group, index) in groups" :key="index" :aria-label="group.title ?? title">
          <h3 v-if="group.title">{{ group.title }}</h3>
          <SideItem v-for="{ label, icon } in group.pages" :key="label" :label="label" :icon="icon" :current="current.label === label" @click="chosen = label" />
        </nav>
      </aside>
    </template>
    <main>
      <header data-tauri-drag-region>
        <h2>{{ current.label }}</h2>
        <IconButton label="Close" :icon="X" :size="18" @click="emit('close')" />
      </header>
      <div v-if="ready" :key="current.label" class="page"><component :is="current.page" v-bind="game ? { game } : {}" /></div>
    </main>
    <InfoBar class="notice" />
    <MenuPopup />
  </ModalShell>
</template>

<style scoped>
.settings[open] {
  grid-template: minmax(0, 1fr) / 216px minmax(0, 1fr);
  width: min(1000px, 100vw - 48px);
  height: min(628px, 100vh - 48px);
  overflow: hidden;
  background: var(--bg);
}

.settings.game[open] {
  height: min(520px, 100vh - 48px);
}

img {
  flex: none;
  width: calc(100% + 16px);
  height: 220px;
  margin: 0 -8px -24px;
  object-fit: cover;
  object-position: top;
}

aside {
  display: flex;
  flex-direction: column;
  gap: 24px;
  overflow-y: auto;
  padding: 0 8px 16px;
  background: var(--side);
}

h1,
header {
  flex: none;
  min-height: 64px;
}

h1 {
  overflow-wrap: anywhere;
}

h1 {
  margin-bottom: -16px;
  padding: 20px 10px 12px;
}

nav {
  display: grid;
  gap: 2px;
}

h3 {
  margin: 0;
  padding: 0 10px 6px;
  color: var(--dim);
  font-size: 12px;
  font-weight: 500;
}

main {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 16px 0 24px;
}

h2 {
  font-size: 20px;
  pointer-events: none;
}

.settings .notice {
  position: absolute;
  bottom: 16px;
  left: 240px;
}

.page {
  display: grid;
  flex: 1;
  align-content: start;
  gap: 24px;
  overflow-y: auto;
  padding: 8px 24px 24px;
}
</style>

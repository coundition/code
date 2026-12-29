<script setup lang="ts">
import { ArrowLeft, ArrowRight, ExternalLink, RefreshCw } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { useShop } from '../../composables/useShop'
import OfflineBadge from '../layout/OfflineBadge.vue'
import WindowControls from '../layout/WindowControls.vue'
import IconButton from '../ui/IconButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'

const { page, step, openInBrowser } = useShop()
const { online } = useNetwork()
</script>

<template>
  <header data-tauri-drag-region>
    <template v-if="online">
      <IconButton label="Back" :icon="ArrowLeft" @click="step('back')" />
      <IconButton label="Forward" :icon="ArrowRight" @click="step('forward')" />
      <IconButton label="Reload" :icon="page?.loading ? LoaderMark : RefreshCw" :size="14" @click="step('reload')" />
    </template>
    <p>{{ page?.host }}</p>
    <IconButton v-if="online" label="Open in browser" :icon="ExternalLink" :size="15" @click="openInBrowser" />
    <OfflineBadge />
    <WindowControls />
  </header>
</template>

<style scoped>
header {
  display: flex;
  flex: none;
  align-items: center;
  gap: 4px;
  height: 52px;
  padding: 0 12px;
}

p {
  flex: 1;
  overflow: hidden;
  padding: 0 8px;
  color: var(--dim);
  text-overflow: ellipsis;
  white-space: nowrap;
  pointer-events: none;
}
</style>

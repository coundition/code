<script setup lang="ts">
import { ArrowLeft, ArrowRight, ExternalLink, RefreshCw } from '@lucide/vue'
import { useNetwork } from '../../composables/useNetwork'
import { usePlace } from '../../composables/usePlace'
import { useShop } from '../../composables/useShop'
import OfflineBadge from '../layout/OfflineBadge.vue'
import IconButton from '../ui/IconButton.vue'
import LoaderMark from '../ui/LoaderMark.vue'

const { current } = usePlace()
const { page, step, openInBrowser } = useShop()
const { online } = useNetwork()
</script>

<template>
  <header :style="{ background: `var(--${current})` }">
    <template v-if="online">
      <IconButton label="Back" :icon="ArrowLeft" @click="step('back')" />
      <IconButton label="Forward" :icon="ArrowRight" @click="step('forward')" />
      <IconButton label="Reload" :icon="page?.loading ? LoaderMark : RefreshCw" :size="14" @click="step('reload')" />
    </template>
    <div class="address">
      <p>{{ page?.host }}</p>
      <IconButton v-if="online" small label="Open in browser" :icon="ExternalLink" :size="14" @click="openInBrowser" />
    </div>
    <OfflineBadge />
  </header>
</template>

<style scoped>
header {
  display: flex;
  flex: none;
  align-items: center;
  gap: 4px;
  height: 44px;
  padding: 0 12px 4px;
}

.address {
  display: flex;
  flex: 1;
  align-items: center;
  min-width: 0;
  height: 32px;
  margin-left: 4px;
  padding: 0 4px 0 12px;
  border-radius: var(--round);
  background: color-mix(in srgb, var(--white) 9%, transparent);
}

p {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

header :deep(.quiet:not(:hover)) {
  color: color-mix(in srgb, var(--white) 72%, transparent);
}
</style>

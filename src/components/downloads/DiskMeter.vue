<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useLibrary } from '../../composables/useLibrary'
import { backend } from '../../lib/backend'
import { bytes } from '../../lib/format'
import type { Disk } from '../../types/game'

const { installed } = useLibrary()
const disk = ref<Disk | null>(null)

const games = computed(() => installed.value.reduce((sum, game) => sum + (game.installed?.size ?? 0), 0))
const share = (value: number) => `${(value / (disk.value?.total ?? 1)) * 100}%`
const other = computed(() => (disk.value ? Math.max(0, disk.value.total - disk.value.free - games.value) : 0))

watch(
  games,
  async () => {
    const settings = await backend.settings()
    disk.value = await backend.diskSpace(settings.install_folder)
  },
  { immediate: true },
)
</script>

<template>
  <div v-if="disk" class="disk">
    <div class="meter" aria-hidden="true">
      <i v-if="games" class="games" :style="{ width: share(games) }" />
      <i class="other" :style="{ width: share(other) }" />
    </div>
    <p>
      <span><b class="games" /> Games {{ bytes(games) }}</span>
      <span><b class="other" /> Other files {{ bytes(other) }}</span>
      <span class="free">{{ bytes(disk.free) }} free of {{ bytes(disk.total) }}</span>
    </p>
  </div>
</template>

<style scoped>
.disk {
  margin-bottom: 12px;
}

.meter {
  display: flex;
  gap: 2px;
  overflow: hidden;
  height: 8px;
  border-radius: var(--small);
  background: var(--raised);
}

.games {
  background: var(--fg);
}

.other {
  background: var(--faint);
}

p {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 24px;
  margin-top: 12px;
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}

b {
  display: inline-block;
  width: 8px;
  height: 8px;
  margin-right: 4px;
  border-radius: var(--small);
}

.free {
  margin-left: auto;
}
</style>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useLibrary } from '../../composables/useLibrary'
import { backend } from '../../lib/backend'
import { bytes, sized } from '../../lib/format'
import type { Disk } from '../../types/game'

const { installed } = useLibrary()
const disk = ref<Disk | null>(null)

const games = computed(() => installed.value.reduce((sum, game) => sum + (game.installed?.size ?? 0), 0))
const bySize = computed(() => [...installed.value].sort((a, b) => b.installed!.size - a.installed!.size))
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
      <i v-for="game in bySize" :key="game.id" :style="{ width: share(game.installed!.size) }"><img v-if="game.cover" :src="sized(game.cover, 360)" alt="" draggable="false" /></i>
      <i class="other" :style="{ width: share(other) }" />
    </div>
    <p>
      <span>{{ bytes(games) }} of games</span>
      <span>{{ bytes(other) }} of other files</span>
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
  height: 40px;
  border-radius: var(--round);
  background: var(--row);
}

i {
  flex: none;
  overflow: hidden;
  min-width: 3px;
  background: var(--faint);
}

.other {
  flex: 0 1 auto;
  background: var(--over);
}

img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 30%;
}

p {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 24px;
  margin-top: 8px;
  color: var(--dim);
  font-variant-numeric: tabular-nums;
}

.free {
  margin-left: auto;
}
</style>

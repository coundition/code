<script setup lang="ts">
import { computed } from 'vue'
import { CHECKING, useGameNumbers } from '../../composables/useGameNumbers'
import { backend } from '../../lib/backend'
import { bytes, day, playTime } from '../../lib/format'
import type { Game } from '../../types/game'
import LoadingText from '../ui/LoadingText.vue'
import TextButton from '../ui/TextButton.vue'

const props = defineProps<{ game: Game }>()
const { played, found, verdict, needs } = useGameNumbers(() => props.game)
const last = computed(() => played.value && day(played.value.last).replace(/^[TY]/, (letter) => letter.toLowerCase()))
</script>

<template>
  <div class="summary">
    <div v-if="played">
      <strong>{{ playTime(played.seconds) }}</strong>
      <p>Last played {{ last }}</p>
    </div>
    <div v-if="needs">
      <LoadingText v-if="needs.download === CHECKING">Checking the size</LoadingText>
      <template v-else-if="needs.download === 'Unknown'">Size unknown</template>
      <template v-else>
        <strong>{{ needs.download }} download</strong>
        <p>Needs {{ needs.disk }} on disk</p>
      </template>
    </div>
    <div v-if="game.installed">{{ bytes(game.installed.size) }} on disk</div>
    <div v-if="game.linux !== 'blocked'">
      <TextButton v-if="found" class="reports" @click="backend.openReports(found.steam_id)">{{ verdict }}</TextButton>
      <LoadingText v-else-if="verdict === CHECKING">{{ verdict }}</LoadingText>
      <template v-else>{{ verdict }}</template>
      <p>ProtonDB</p>
    </div>
  </div>
</template>

<style scoped>
.summary {
  display: grid;
  gap: 12px;
  font-variant-numeric: tabular-nums;
}

strong {
  font-size: 17px;
  font-weight: 600;
}

p {
  color: var(--dim);
}

.reports {
  white-space: normal;
}
</style>

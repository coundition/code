<script setup lang="ts">
import { computed } from 'vue'
import { useAbout } from '../../composables/useAbout'
import { CHECKING, useGameNumbers } from '../../composables/useGameNumbers'
import { statusOf } from '../../composables/useStatus'
import { backend } from '../../lib/backend'
import { bytes, date, day, playTime } from '../../lib/format'
import type { Game } from '../../types/game'
import LoadingText from '../ui/LoadingText.vue'
import TextButton from '../ui/TextButton.vue'

const PROTONDB = 'ProtonDB'

const props = defineProps<{ game: Game }>()
const { about } = useAbout()
const { played, found, verdict, needs } = useGameNumbers(() => props.game)

const facts = computed(() => {
  const { installed, developer } = props.game
  const info = about.value[props.game.id]
  const list: [string, string | null | undefined][] = [['Status', statusOf(props.game)]]
  if (props.game.linux !== 'blocked') list.push([PROTONDB, verdict.value])
  if (needs.value) list.push(['Download', needs.value.download], ['Disk space', needs.value.disk])
  if (played.value) list.push(['Last played', day(played.value.last)], ['Play time', playTime(played.value.seconds)])
  if (installed) list.push(['Size', bytes(installed.size)], ['Version', installed.version])
  list.push(['Genres', info?.genres.join(', ')], ['Modes', info?.modes.join(', ')])
  list.push(['Released', info?.released && date(info.released)], ['Developer', developer ?? info?.developers.join(', ')])
  list.push(['Publisher', info?.publishers.join(', ')])
  return list.filter((fact): fact is [string, string] => !!fact[1])
})
</script>

<template>
  <dl>
    <template v-for="[label, value] in facts" :key="label">
      <dt>{{ label }}</dt>
      <dd v-if="label === PROTONDB && found"><TextButton class="reports" @click="backend.openReports(found.steam_id)">{{ value }}</TextButton></dd>
      <dd v-else><LoadingText v-if="value === CHECKING">{{ value }}</LoadingText><template v-else>{{ value }}</template></dd>
    </template>
  </dl>
</template>

<style scoped>
dl {
  display: grid;
  grid-template-columns: 84px 1fr;
  gap: 8px 12px;
  margin: 2px 0;
}

dt {
  color: var(--dim);
}

dd {
  margin: 0;
  overflow-wrap: anywhere;
  font-variant-numeric: tabular-nums;
}

.reports {
  white-space: normal;
}
</style>

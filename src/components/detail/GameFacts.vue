<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useAbout } from '../../composables/useAbout'
import { useDlc } from '../../composables/useDlc'
import { useDownloads } from '../../composables/useDownloads'
import { useFaces } from '../../composables/useFaces'
import { useInstallSizes } from '../../composables/useInstallSizes'
import { useNetwork } from '../../composables/useNetwork'
import { useReports } from '../../composables/useReports'
import { statusOf } from '../../composables/useStatus'
import { useSupport } from '../../composables/useSupport'
import { useView } from '../../composables/useView'
import { backend } from '../../lib/backend'
import { bytes, date, day, playTime } from '../../lib/format'
import type { Game, Reports } from '../../types/game'
import LoadingText from '../ui/LoadingText.vue'
import TextButton from '../ui/TextButton.vue'

const CHECK_DELAY = 400
const CHECKING = 'Checking'
const PROTONDB = 'ProtonDB'
const DLC = 'DLC'
const VERDICTS: Record<Reports['tier'], string> = {
  platinum: 'Runs perfectly',
  gold: 'Runs well',
  silver: 'Small problems',
  bronze: 'Often crashes',
  borked: "Doesn't run",
}

const props = defineProps<{ game: Game; full?: boolean }>()
const { about } = useAbout()
const { reports, failed } = useReports()
const { downloads } = useDownloads()
const { sizes, check } = useInstallSizes()
const { canInstall } = useSupport()
const { playedOf } = useFaces()
const { merged, dialog } = useView()
const { dlcOf, check: checkDlc } = useDlc()
const { online } = useNetwork()
const unknown = ref(false)
const size = computed(() => sizes.value[props.game.id])
const installable = computed(() => !props.game.installed && canInstall(props.game))
const idle = computed(() => installable.value && !downloads.value[props.game.id])

const dlc = computed(() => dlcOf(props.game))
const found = computed(() => reports.value[props.game.id])

const verdict = computed(() => {
  if (found.value) return `${VERDICTS[found.value.tier]}, ${found.value.total.toLocaleString('en-GB')} reports`
  if (found.value === null) return 'No reports found'
  return failed.value[props.game.id] || !online.value ? 'Unknown' : CHECKING
})

const facts = computed(() => {
  const { installed, developer } = props.game
  const played = playedOf(props.game, merged.value)
  const info = about.value[props.game.id]
  const list: [string, string | null | undefined][] = [['Status', statusOf(props.game)]]
  if (props.game.linux !== 'blocked') list.push([PROTONDB, verdict.value])
  if (installable.value && (size.value || idle.value)) {
    const missing = unknown.value || !online.value ? 'Unknown' : CHECKING
    list.push(['Download', size.value ? bytes(size.value.download) : missing], ['Disk space', size.value ? bytes(size.value.disk) : missing])
  }
  if (played) list.push(['Last played', day(played.last)], ['Play time', playTime(played.seconds)])
  if (installed) list.push(['Size', bytes(installed.size)], ['Version', installed.version])
  if (installed && dlc.value.length) list.push([DLC, `${dlc.value.filter((item) => item.installed || !item.downloadable).length} of ${dlc.value.length} installed`])
  list.push(['Genres', info?.genres.join(', ')])
  if (props.full) list.push(['Modes', info?.modes.join(', ')])
  list.push(['Released', info?.released && date(info.released)], ['Developer', developer ?? info?.developers.join(', ')])
  if (props.full) list.push(['Publisher', info?.publishers.join(', ')])
  return list.filter((fact): fact is [string, string] => !!fact[1])
})

watch(
  [() => props.game.id, () => idle.value && online.value],
  ([id, wanted], _, onCleanup) => {
    unknown.value = false
    if (!wanted) return
    let current = true
    const timer = setTimeout(() => check(id).catch(() => (unknown.value ||= current)), CHECK_DELAY)
    onCleanup(() => {
      current = false
      clearTimeout(timer)
    })
  },
  { immediate: true },
)

watch(
  [() => props.game.id, () => props.game.store === 'gog' && !!props.game.installed && online.value],
  ([id, wanted], _, onCleanup) => {
    if (!wanted) return
    const timer = setTimeout(() => checkDlc(id), CHECK_DELAY)
    onCleanup(() => clearTimeout(timer))
  },
  { immediate: true },
)
</script>

<template>
  <dl :class="{ full }">
    <template v-for="[label, value] in facts" :key="label">
      <dt>{{ label }}</dt>
      <dd v-if="label === PROTONDB && found"><TextButton class="reports" @click="backend.openReports(found.steam_id)">{{ value }}</TextButton></dd>
      <dd v-else-if="label === DLC && !full"><TextButton aria-haspopup="dialog" @click="dialog = 'dlc'">{{ value }}</TextButton></dd>
      <dd v-else v-tip.cut="value"><LoadingText v-if="value === CHECKING">{{ value }}</LoadingText><template v-else>{{ value }}</template></dd>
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
  overflow: hidden;
  margin: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.reports {
  white-space: normal;
}

.full dd {
  overflow-wrap: anywhere;
  white-space: normal;
}
</style>

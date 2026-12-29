import { computed, ref, watch } from 'vue'
import { bytes } from '../lib/format'
import type { Game, Reports } from '../types/game'
import { useDownloads } from './useDownloads'
import { useFaces } from './useFaces'
import { useInstallSizes } from './useInstallSizes'
import { useNetwork } from './useNetwork'
import { useReports } from './useReports'
import { useSupport } from './useSupport'
import { useView } from './useView'

export const CHECKING = 'Checking'
const CHECK_DELAY = 400
const VERDICTS: Record<Reports['tier'], string> = {
  platinum: 'Runs perfectly',
  gold: 'Runs well',
  silver: 'Small problems',
  bronze: 'Often crashes',
  borked: "Doesn't run",
}

const { reports, failed } = useReports()
const { downloads } = useDownloads()
const { sizes, check } = useInstallSizes()
const { canInstall } = useSupport()
const { playedOf } = useFaces()
const { merged } = useView()
const { online } = useNetwork()

export function useGameNumbers(game: () => Game) {
  const unknown = ref(false)
  const installable = computed(() => !game().installed && canInstall(game()))
  const idle = computed(() => installable.value && !downloads.value[game().id])
  const played = computed(() => playedOf(game(), merged.value))
  const found = computed(() => reports.value[game().id])

  const verdict = computed(() => {
    if (found.value) return `${VERDICTS[found.value.tier]}, ${found.value.total.toLocaleString('en-GB')} reports`
    if (found.value === null) return 'No reports found'
    return failed.value[game().id] || !online.value ? 'Unknown' : CHECKING
  })

  const needs = computed(() => {
    const size = sizes.value[game().id]
    if (!installable.value || (!size && !idle.value)) return null
    const missing = unknown.value || !online.value ? 'Unknown' : CHECKING
    return { download: size ? bytes(size.download) : missing, disk: size ? bytes(size.disk) : missing }
  })

  watch(
    [() => game().id, () => idle.value && online.value],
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

  return { played, found, verdict, needs }
}

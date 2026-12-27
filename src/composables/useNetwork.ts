import { ref } from 'vue'
import { backend } from '../lib/backend'

const RETRY = 10_000

const online = ref(true)
const checking = ref(false)
let running: Promise<boolean> | null = null
let checked = 0
let timer: ReturnType<typeof setTimeout> | undefined

async function ask() {
  clearTimeout(timer)
  checking.value = true
  online.value = await backend.isOnline().catch(() => online.value)
  checking.value = false
  checked = Date.now()
  running = null
  if (!online.value) timer = setTimeout(check, RETRY)
  return online.value
}

function check(): Promise<boolean> {
  running ??= ask()
  return running
}

function checkSometimes() {
  if (Date.now() - checked > RETRY) check()
}

function start() {
  addEventListener('online', check)
  addEventListener('offline', check)
  addEventListener('focus', checkSometimes)
}

export const useNetwork = () => ({ online, checking, start, check, checkSometimes })

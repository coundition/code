import { ref } from 'vue'

export interface Notice {
  text: string
  error: boolean
}

const notice = ref<Notice | null>(null)
let timer: ReturnType<typeof setTimeout> | undefined

function show(text: string, error: boolean) {
  clearTimeout(timer)
  notice.value = { text, error }
  if (!error) timer = setTimeout(dismiss, 6000)
}

function dismiss() {
  notice.value = null
}

export const useNotice = () => ({
  notice,
  dismiss,
  say: (text: string) => show(text, false),
  fail: (error: unknown) => show(String(error), true),
})

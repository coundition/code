import { ref, type Directive } from 'vue'

type Text = string | false | undefined

const DELAY = 450
const NEXT_WITHIN = 300

const tip = ref<{ text: string; box: DOMRect } | null>(null)
const texts = new WeakMap<HTMLElement, Text>()
let owner: HTMLElement | null = null
let timer: ReturnType<typeof setTimeout> | undefined
let closed = 0

function textOf(el: HTMLElement) {
  const text = texts.get(el)
  if (text !== undefined) return text
  return el.innerText?.trim() ? null : el.getAttribute('aria-label')
}

function show(el: HTMLElement) {
  const text = textOf(el)
  if (text) tip.value = { text, box: el.getBoundingClientRect() }
}

function plan(el: HTMLElement, onlyCut: boolean) {
  hide()
  if (onlyCut && el.scrollWidth <= el.clientWidth) return
  owner = el
  timer = setTimeout(() => show(el), Date.now() - closed < NEXT_WITHIN ? 0 : DELAY)
}

function hide() {
  clearTimeout(timer)
  if (tip.value) closed = Date.now()
  tip.value = null
  owner = null
}

export const vTip: Directive<HTMLElement, Text, 'cut'> = {
  mounted(el, { value, modifiers }) {
    texts.set(el, value)
    el.addEventListener('pointerenter', (event) => event.pointerType !== 'touch' && plan(el, !!modifiers.cut))
    el.addEventListener('pointerleave', hide)
    el.addEventListener('focus', () => document.documentElement.classList.contains('keys') && plan(el, !!modifiers.cut))
    el.addEventListener('blur', hide)
  },
  updated(el, { value }) {
    texts.set(el, value)
    if (owner !== el || !tip.value) return
    if (!textOf(el)) hide()
    else if (textOf(el) !== tip.value.text) show(el)
  },
  beforeUnmount(el) {
    if (owner === el) hide()
  },
}

export function trackTips() {
  for (const event of ['pointerdown', 'keydown', 'wheel', 'scroll', 'blur']) {
    addEventListener(event, (sent) => (event !== 'blur' || sent.target === window) && hide(), { capture: true, passive: true })
  }
}

export const useTip = () => ({ tip })

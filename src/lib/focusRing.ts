const moves = ['Tab', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight']

export function trackFocusRing() {
  const root = document.documentElement
  addEventListener('keydown', (event) => moves.includes(event.key) && root.classList.add('keys'), true)
  addEventListener('pointerdown', () => root.classList.remove('keys'), true)
}

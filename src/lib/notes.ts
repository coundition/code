import type { Block } from '../types/game'

const plain = (text: string) => text.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/[*`]/g, '').trim()

export function readNotes(markdown: string): Block[] {
  return markdown
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      if (line.startsWith('#')) return { kind: 'heading', text: plain(line.replace(/^#+/, '')) }
      if (/^[-*]\s/.test(line)) return { kind: 'item', text: plain(line.slice(1)) }
      return { kind: 'text', text: plain(line) }
    })
}

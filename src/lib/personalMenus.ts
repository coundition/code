import { Eye, EyeOff, Layers, Pencil, Plus, Star, StarOff, Trash2 } from '@lucide/vue'
import { useCollections } from '../composables/useCollections'
import { useMenu, type MenuEntry } from '../composables/useMenu'
import { useNotice } from '../composables/useNotice'
import { usePersonal } from '../composables/usePersonal'
import { useView } from '../composables/useView'
import type { Collection, Game } from '../types/game'

const { isFavourite, isHidden, change } = usePersonal()
const { collections, dialog, isIn, toggle } = useCollections()
const { say } = useNotice()
const view = useView()

function openCollections(game: Game, x: number, y: number) {
  const show = () => useMenu().show(entries(), x, y)
  const entries = (): MenuEntry[] => [
    ...collections.value.map((collection) => ({
      label: collection.name,
      checked: isIn(collection, game),
      stay: true,
      run: () => {
        toggle(collection, game)
        show()
      },
    })),
    ...(collections.value.length ? ['line' as const] : []),
    { label: 'New collection', icon: Plus, run: () => (dialog.value = { kind: 'new', game }) },
  ]
  show()
}

function setHidden(game: Game, hidden: boolean) {
  change(game, { hidden })
  view.select(null)
  say(hidden ? `${game.title} is hidden. Find it under Filter > Hidden games.` : `${game.title} is back in your library`)
}

export function personalEntries(game: Game, x: number, y: number): MenuEntry[] {
  const [favourite, hidden] = [isFavourite(game), isHidden(game)]
  return [
    { label: favourite ? 'Remove from favourites' : 'Add to favourites', icon: favourite ? StarOff : Star, run: () => change(game, { favourite: !favourite }) },
    { label: 'Collections', icon: Layers, more: true, run: () => openCollections(game, x, y) },
    { label: hidden ? 'Show in library again' : 'Hide', icon: hidden ? Eye : EyeOff, run: () => setHidden(game, !hidden) },
  ]
}

export function openCollectionMenu(collection: Collection, event: MouseEvent) {
  const entries: MenuEntry[] = [
    { label: 'Rename', icon: Pencil, run: () => (dialog.value = { kind: 'rename', collection }) },
    'line',
    { label: 'Delete collection', icon: Trash2, run: () => (dialog.value = { kind: 'delete', collection }), danger: true },
  ]
  useMenu().show(entries, event.clientX, event.clientY)
}

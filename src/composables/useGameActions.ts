import { ref } from 'vue'
import { backend } from '../lib/backend'
import type { Game, Work } from '../types/game'
import { useDownloads } from './useDownloads'
import { useLibrary } from './useLibrary'
import { useNotice } from './useNotice'

const removing = ref<string[]>([])
const { install } = useDownloads()
const { reload } = useLibrary()
const { say, fail } = useNotice()

function start(game: Game, work: Work) {
  const folder = game.installed?.folder
  if (folder) install(game.id, folder.slice(0, folder.lastIndexOf('/')), false, work)
}

const update = (game: Game) => start(game, { kind: 'install' })
const repair = (game: Game) => start(game, { kind: 'repair' })
const changeDlc = (game: Game, add: string[], remove: string[]) => start(game, { kind: 'dlc', add, remove })

async function uninstall(game: Game) {
  removing.value.push(game.id)
  try {
    await backend.uninstall(game.id)
    await reload()
    say(`${game.title} uninstalled`)
  } catch (error) {
    fail(error)
  } finally {
    removing.value = removing.value.filter((id) => id !== game.id)
  }
}

async function setShortcut(game: Game, wanted: boolean) {
  try {
    await backend.setShortcut(game.id, wanted)
    await reload()
    say(wanted ? `Shortcut added for ${game.title}` : `Shortcut removed for ${game.title}`)
  } catch (error) {
    fail(error)
  }
}

const openFolder = (game: Game) => backend.openFolder(game.id).catch(fail)
const openPrefix = (game: Game) => backend.openPrefix(game.id).catch(fail)
const openRockstar = (game: Game) => backend.openRockstar(game.id).catch(fail)
const openLog = (game: Game) => backend.openLog(game.id).catch(fail)

export const useGameActions = () => ({ removing, update, repair, changeDlc, uninstall, setShortcut, openFolder, openPrefix, openRockstar, openLog })

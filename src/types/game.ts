export type Store = 'epic' | 'gog' | 'itch'

export type Connectable = Exclude<Store, 'itch'>

export type Section = 'store' | 'wishlist' | 'free' | 'dreamlist' | 'account'

export interface Area {
  x: number
  y: number
  width: number
  height: number
}

export type ShopUpdate = { store: Connectable } & ({ event: 'loading' | 'loaded'; host: string } | { event: 'moved'; section: Section } | { event: 'library' } | { event: 'download' })

export interface Installed {
  folder: string
  size: number
  version: string
  outdated: boolean
  shortcut: boolean
}

export interface Game {
  id: string
  store: Store
  title: string
  developer: string | null
  description: string | null
  cover: string | null
  hero: string | null
  needs_launcher: string | null
  installed: Installed | null
  played: { last: number; seconds: number } | null
  linux: 'works' | 'offline_only' | 'unsupported' | 'blocked'
}

export interface Settings {
  install_folder: string
  parts_at_once: number
  proton: string | null
  overlay: boolean
  game_mode: boolean
  minimize_while_playing: boolean
  keep_running: boolean
  start_page: 'all' | 'installed'
  cloud_saves: boolean
  back_up_saves: boolean
}

export interface Choices {
  favourite: boolean
  hidden: boolean
  preferred: boolean
  proton: string | null
  overlay: boolean | null
  game_mode: boolean | null
  cloud_saves: boolean | null
  opengl: boolean
  auto_update: boolean
  launch_options: string
}

export interface Collection {
  id: string
  name: string
  games: string[]
}

export interface Personal {
  games: Record<string, Partial<Choices>>
  collections: Collection[]
}

export interface PlayTools {
  protons: string[]
  overlay: boolean
  game_mode: boolean
}

export interface Usage {
  prefixes: number
  logs: number
  library: number
}

export interface Disk {
  free: number
  total: number
}

export interface Leftovers {
  place: string
  size: number
}

export interface InstallSize {
  download: number
  disk: number
}

export interface Block {
  kind: 'heading' | 'text' | 'item'
  text: string
}

export interface About {
  summary: string | null
  details: Block[]
  genres: string[]
  modes: string[]
  developers: string[]
  publishers: string[]
  released: string | null
  pictures: { small: string; large: string }[]
  videos: { id: string; name: string | null }[]
}

export interface Reports {
  steam_id: number
  tier: 'platinum' | 'gold' | 'silver' | 'bronze' | 'borked'
  total: number
}

export type Download =
  | { state: 'queued' | 'preparing' | 'paused' }
  | { state: 'checking'; percent: number }
  | { state: 'downloading'; percent: number; eta_seconds: number; bytes_per_second: number; disk_per_second: number; parts_done: number; parts: number; total: number; server: string | null }

export type DownloadUpdate = { id: string } & (Download | { state: 'done' | 'cancelled' } | { state: 'failed'; error: string })

export type Session = 'starting' | 'syncing' | 'preparing' | 'running'

export type SessionUpdate = { id: string } & ({ state: Session } | { state: 'stopped'; error: string | null })

export type Work = { kind: 'install' | 'repair' } | { kind: 'dlc'; add: string[]; remove: string[] }

export interface Dlc {
  id: string
  title: string
  size: number | null
  downloadable: boolean
  installed: boolean
}

export interface Backup {
  name: string
  size: number
}

export type SavesUpdate = { id: string } & ({ kind: 'conflict'; times: { local_time: number; cloud_time: number }; play: boolean } | { kind: 'problem'; text: string })

export interface TrayGame {
  id: string
  label: string
  enabled: boolean
}

export interface Offer {
  version: string
  notes: string
}

export type UpdateKind = 'package' | 'appimage' | 'development'

export interface UpdateProgress {
  received: number
  total: number | null
}

export type Obstacle = 'game' | 'download'

export type SignInUpdate = { store: Connectable } & (
  | { state: 'checking' }
  | { state: 'connected'; name: string }
  | { state: 'failed'; error: string }
)

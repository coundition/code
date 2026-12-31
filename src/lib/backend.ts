import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { About, Area, Backup, Connectable, Disk, Dlc, DownloadUpdate, Game, InstallSize, Leftovers, Obstacle, Offer, Personal, SessionUpdate, Settings, SignInUpdate, PlayTools, Reports, SavesUpdate, Section, ShopUpdate, TrayGame, UpdateKind, UpdateProgress, Usage, Work } from '../types/game'

export const backend = {
  accounts: () => invoke<Partial<Record<Connectable, string>>>('accounts'),
  signIn: (store: Connectable) => invoke<void>('sign_in', { store }),
  signInWithCode: (store: Connectable, code: string) => invoke<void>('sign_in_code', { store, code }),
  signInWithBrowser: (store: Connectable) => invoke<void>('sign_in_browser', { store }),
  signOut: (store: Connectable) => invoke<void>('sign_out', { store }),
  cachedLibrary: () => invoke<Game[]>('library_cached'),
  refreshLibrary: (store: Connectable) => invoke<void>('library_refresh', { store }),
  checkSupport: (store: Connectable) => invoke<boolean>('library_support', { store }),
  installSize: (id: string) => invoke<InstallSize>('install_size', { id }),
  about: (id: string) => invoke<About | null>('game_about', { id }),
  reports: (id: string) => invoke<Reports | null>('game_reports', { id }),
  personal: () => invoke<Personal>('personal_get'),
  savePersonal: (personal: Personal) => invoke<void>('personal_save', { personal }),
  settings: () => invoke<Settings>('settings_get'),
  saveSettings: (settings: Settings) => invoke<void>('settings_save', { settings }),
  playTools: () => invoke<PlayTools>('play_tools'),
  storageUsage: () => invoke<Usage>('storage_usage'),
  deleteLogs: () => invoke<void>('delete_logs'),
  activeDownloads: () => invoke<DownloadUpdate[]>('active_downloads'),
  activeGames: () => invoke<SessionUpdate[]>('active_games'),
  openDataFolder: () => invoke<void>('open_data_folder'),
  openProjectPage: (page: 'home' | 'issue' | 'changelog') => invoke<void>('open_project_page', { page }),
  systemDetails: () => invoke<string>('system_details'),
  diskSpace: (folder: string) => invoke<Disk | null>('disk_space', { folder }),
  install: (id: string, folder: string, work: Work) => invoke<void>('install_start', { id, folder, work }),
  knownDlc: () => invoke<Record<string, Dlc[]>>('dlc_known'),
  refreshDlc: (id: string) => invoke<Dlc[]>('dlc_refresh', { id }),
  backups: (id: string) => invoke<Backup[]>('saves_backups', { id }),
  backUp: (id: string) => invoke<boolean>('saves_back_up', { id }),
  restore: (id: string, name: string) => invoke<void>('saves_restore', { id, name }),
  settleSaves: (id: string, keep: 'computer' | 'cloud') => invoke<void>('saves_settle', { id, keep }),
  openBackups: (id: string) => invoke<void>('saves_open', { id }),
  cancelInstall: (id: string, remove: boolean) => invoke<void>('install_cancel', { id, delete: remove }),
  leftovers: (id: string) => invoke<Leftovers | null>('install_leftovers', { id }),
  gamesOnDisk: () => invoke<string[]>('games_on_disk'),
  alreadyThere: (id: string, folder: string) => invoke<Leftovers | null>('install_already_there', { id, folder }),
  uninstall: (id: string) => invoke<void>('uninstall', { id }),
  openRockstar: (id: string) => invoke<void>('rockstar_launcher', { id }),
  play: (id: string) => invoke<void>('game_play', { id }),
  openFolder: (id: string) => invoke<void>('open_game_folder', { id }),
  openLog: (id: string) => invoke<void>('open_game_log', { id }),
  openPrefix: (id: string) => invoke<void>('open_game_prefix', { id }),
  videoPage: (id: string) => invoke<string>('video_page', { id }),
  isOnline: () => invoke<boolean>('is_online'),
  openVideo: (id: string) => invoke<void>('open_video', { id }),
  openReports: (steamId: number) => invoke<void>('open_reports', { steamId }),
  stop: (id: string) => invoke<void>('game_stop', { id }),
  showWindow: () => invoke<void>('show_window'),
  quit: (stopDownloads: boolean) => invoke<void>('quit', { stopDownloads }),
  setShortcut: (id: string, wanted: boolean) => invoke<void>('set_shortcut', { id, wanted }),
  wantedGame: () => invoke<string | null>('wanted_game'),
  updateKind: () => invoke<UpdateKind | null>('update_kind'),
  checkUpdate: () => invoke<Offer | null>('update_check'),
  downloadUpdate: () => invoke<void>('update_download'),
  installUpdate: () => invoke<boolean>('update_install'),
  openShop: (store: Connectable, section: Section, area: Area, go: boolean) => invoke<void>('shop_open', { store, section, area, go }),
  prepareShop: (store: Connectable) => invoke<void>('shop_prepare', { store }),
  resizeShop: (store: Connectable, area: Area) => invoke<void>('shop_resize', { store, area }),
  hideShop: (store: Connectable) => invoke<void>('shop_hide', { store }),
  closeShop: (store: Connectable) => invoke<void>('shop_close', { store }),
  stepShop: (store: Connectable, step: 'back' | 'forward' | 'reload') => invoke<void>('shop_step', { store, step }),
  openShopInBrowser: (store: Connectable) => invoke<void>('shop_browser', { store }),
  setTrayDownload: (current: string) => invoke<void>('set_tray_download', { current }),
  setTrayGames: (games: TrayGame[] | null) => invoke<void>('set_tray_games', { games }),
}

export const onSignIn = (run: (update: SignInUpdate) => void) =>
  listen<SignInUpdate>('store://sign-in', (event) => run(event.payload))

export const onDownload = (run: (update: DownloadUpdate) => void) =>
  listen<DownloadUpdate>('install://status', (event) => run(event.payload))

export const onSession = (run: (update: SessionUpdate) => void) =>
  listen<SessionUpdate>('game://session', (event) => run(event.payload))

export const onSaves = (run: (update: SavesUpdate) => void) =>
  listen<SavesUpdate>('game://saves', (event) => run(event.payload))

export const onObstacle = (run: (obstacle: Obstacle) => void) =>
  listen<Obstacle>('app://obstacle', (event) => run(event.payload))

export const onTray = (run: (item: string) => void) =>
  listen<string>('app://tray', (event) => run(event.payload))

export const onPlay = (run: () => void) => listen('app://play', run)

export const onShop = (run: (update: ShopUpdate) => void) =>
  listen<ShopUpdate>('shop://page', (event) => run(event.payload))

export const onUpdateProgress = (run: (progress: UpdateProgress) => void) =>
  listen<UpdateProgress>('app://update', (event) => run(event.payload))

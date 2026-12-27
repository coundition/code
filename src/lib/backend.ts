import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type { Disk, DownloadUpdate, Game, InstallSize, SessionUpdate, Settings, SignInUpdate, PlayTools, Usage } from '../types/game'

export const backend = {
  account: () => invoke<string | null>('epic_account'),
  signIn: () => invoke<void>('epic_sign_in'),
  signInWithCode: (code: string) => invoke<void>('epic_sign_in_code', { code }),
  openBrowser: () => invoke<void>('epic_open_browser'),
  signOut: () => invoke<void>('epic_sign_out'),
  cachedLibrary: () => invoke<Game[]>('library_cached'),
  refreshLibrary: () => invoke<Game[]>('library_refresh'),
  installSize: (id: string) => invoke<InstallSize>('install_size', { id }),
  settings: () => invoke<Settings>('settings_get'),
  saveSettings: (settings: Settings) => invoke<void>('settings_save', { settings }),
  playTools: () => invoke<PlayTools>('play_tools'),
  storageUsage: () => invoke<Usage>('storage_usage'),
  deleteLogs: () => invoke<void>('delete_logs'),
  activeDownloads: () => invoke<DownloadUpdate[]>('active_downloads'),
  activeGames: () => invoke<SessionUpdate[]>('active_games'),
  openDataFolder: () => invoke<void>('open_data_folder'),
  diskSpace: (folder: string) => invoke<Disk | null>('disk_space', { folder }),
  install: (id: string, folder: string) => invoke<void>('install_start', { id, folder }),
  cancelInstall: (id: string) => invoke<void>('install_cancel', { id }),
  uninstall: (id: string) => invoke<void>('uninstall', { id }),
  play: (id: string) => invoke<void>('game_play', { id }),
  openFolder: (id: string) => invoke<void>('open_game_folder', { id }),
  openLog: (id: string) => invoke<void>('open_game_log', { id }),
  stop: (id: string) => invoke<void>('game_stop', { id }),
}

export const onSignIn = (run: (update: SignInUpdate) => void) =>
  listen<SignInUpdate>('epic://sign-in', (event) => run(event.payload))

export const onDownload = (run: (update: DownloadUpdate) => void) =>
  listen<DownloadUpdate>('install://status', (event) => run(event.payload))

export const onSession = (run: (update: SessionUpdate) => void) =>
  listen<SessionUpdate>('game://session', (event) => run(event.payload))

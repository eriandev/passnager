import type { RouteId } from '$app/types'

export interface AppInfo {
  name: string
  version: string
  tauriVersion: string
  target: AppTargetInfo
  runtime: AppRuntimeInfo
}
export interface AppTargetInfo {
  os: string
  arch: string
  debug: boolean
  triple: string
  family: string
  pointerWidth: number
}
export interface AppRuntimeInfo {
  rustc: string
  sqlite: string
  crypto: CryptoInfo
}
export interface CryptoInfo {
  kdf: string
  cipher: string
  argon2: string
  aesGcm: string
  provider: string
  libsodium: string | null
}
export interface EntryProps {
  id: string
  createdAt: string
  updatedAt: string
  categoryId: string | null
}
export interface EntryPasswordData {
  url: string
  username: string
  /**
   * `null` means "leave the stored password alone", which is why this is not
   * optional: "no new password" is a value the update takes deliberately, not an
   * absence of one, and `null` says exactly that. `add` narrows it to a `string`
   * with `EntryPasswordData & { password: string }`.
   */
  password: string | null
  categoryId: string | null
}
export interface EntryPasswordProps extends EntryProps {
  url: string
  username: string
}
export interface EntryCategoryData {
  name: string
  icon: string | null
  color: string | null
}
export interface EntryCategoryProps {
  id: string
  name: string
  icon: string | null
  color: string | null
}
export interface EntryNoteData {
  title: string
  color: string | null
  content: string | null
  categoryId: string | null
}
export interface EntryNoteProps extends EntryProps {
  title: string
  color: string | null
}
/**
 * What an item does when activated. A union rather than three optional fields so
 * every item states exactly one behavior: an item that could both navigate and
 * open a modal would be a contradiction, and an item with none would be a dead
 * row — which is what "Change master password" rendered before this existed.
 */
export type SettingsAction =
  /** Navigate inside the current window. */
  | { type: 'route'; to: RouteId }
  /** Open the modal the settings page owns, identified by id. */
  | { type: 'modal'; id: SettingsModalId }

/** The modals the settings page knows how to open. */
export enum SettingsModalId {
  SHOW_ABOUT = 'show-about-app',
  UPDATE_MASTER = 'update-master-password',
}

export interface SettingsItem {
  title: string
  icon?: string
  action: SettingsAction
}
export interface SettingsSection {
  title?: string
  items: SettingsItem[]
}
/**
 * What the backend found when it opened the vault.
 *
 * Mirrors `VaultStatus` in `src-tauri/src/migrations.rs`, which is also where the
 * JSON shape is pinned by a test — a rename on that side would not fail here, so the
 * test there is what keeps the two in step.
 *
 * Tagged on `state` rather than a bare string so a refusal can carry the vault it is
 * about: the path is what someone needs in front of them, and the version is what
 * separates "this file is too old to read" from "this file is newer than the app".
 * The two are not interchangeable advice — one means go back to an older build, the
 * other means update this one — so the frontend branches on the variant rather than
 * on a single error.
 */
export type VaultStatus =
  | { state: 'current' }
  | { state: 'needsMigration'; path: string }
  | { state: 'fromTheFuture'; path: string; version: number }

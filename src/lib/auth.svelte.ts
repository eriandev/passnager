import { invoke } from '@tauri-apps/api/core'
import { useCategories } from '#lib/category.svelte.ts'
import { usePasswords } from '#lib/password.svelte.ts'
import { useNotes } from '#lib/note.svelte.ts'
import type { VaultStatus } from '#lib/types.ts'

let initialized = false
let isUnlocked = $state(false)
let isConfigured: boolean | null = $state(null)
// What the backend made of the vault file at startup. `null` until it has been
// asked, which is different from `current`: the first means "not known yet" and the
// second means "known to be fine".
let vaultStatus: VaultStatus | null = $state(null)
// Set when the check could not be completed. Kept apart from `isConfigured` so a
// failure never turns into a claim: `is_master_configured` used to answer `false`
// on any database error, which is indistinguishable from a first run, so a vault
// whose database could not be read looked like an empty one and its owner was sent
// to `/setup`. Leaving the state unknown is what makes that visible.
let configuredError: string | null = $state(null)

// A failure backs off and retries: a transient SQLite lock clears on its own, so
// retrying is what turns "restart the app" into "wait a moment".
const RETRY_BASE_MS = 500
const RETRY_MAX_MS = 10_000
let retryMs = RETRY_BASE_MS
let retryTimer: ReturnType<typeof setTimeout> | undefined

function scheduleRetry() {
  clearTimeout(retryTimer)
  retryTimer = setTimeout(() => void doCheckConfigured(), retryMs)
  retryMs = Math.min(retryMs * 2, RETRY_MAX_MS)
}

async function doCheckConfigured() {
  try {
    // Asked first, and before anything that needs a connection, because in a refused
    // state nothing else answers. Those commands look for state the backend did not
    // register — there is no connection to a vault this build will not open — so
    // asking them first means retrying a question that can never be answered, and
    // the retry loop is what a user is left looking at.
    const status: VaultStatus = await invoke('vault_status')
    vaultStatus = status

    if (status.state !== 'current') {
      // The answer comes from the file, and the file does not change while the app is
      // running, so there is nothing here a retry could resolve: the way out is a
      // different build, not another attempt. `isConfigured` stays `null` on purpose —
      // the question was never asked, and callers must not read that as an answer.
      isConfigured = null
      configuredError = null
      initialized = true
      return
    }

    const configured: boolean = await invoke('is_master_configured')
    isConfigured = configured
    configuredError = null
    retryMs = RETRY_BASE_MS
    initialized = true
  } catch (e) {
    // `null` means "not known yet", which is now also what a failure leaves
    // behind. Callers must not read that as `false`.
    isConfigured = null
    configuredError = e instanceof Error ? e.message : String(e)
    scheduleRetry()
  }
}

export function useAuth() {
  if (!initialized) doCheckConfigured()

  const setup = async (password: string) => {
    try {
      await invoke('setup_master_password', { password })
      isUnlocked = true
      isConfigured = true
      configuredError = null
      return true
    } catch {
      return false
    }
  }

  const unlock = async (password: string) => {
    try {
      await invoke('verify_master_password', { password })
      isUnlocked = true
      return true
    } catch {
      return false
    }
  }

  const changePassword = async (oldPassword: string, newPassword: string) => {
    try {
      await invoke('change_master_password', { oldPassword, newPassword })
      return true
    } catch {
      return false
    }
  }

  const lock = async () => {
    useNotes().wipe()
    usePasswords().wipe()
    useCategories().wipe()

    isUnlocked = false
    try {
      await invoke('lock_session')
    } catch {
      /* best-effort */
    }
  }

  // Asks for the check again right away, for someone who would rather not wait
  // out the backoff.
  const retryCheck = async () => {
    clearTimeout(retryTimer)
    retryMs = RETRY_BASE_MS
    await doCheckConfigured()
  }

  return {
    get isConfigured() {
      return isConfigured
    },
    // Surfaced so a caller can tell a vault that could not be read from a vault that does not exist.
    get configuredError() {
      return configuredError
    },
    get vaultStatus() {
      return vaultStatus
    },
    // Whether the vault is known to be unusable. The one condition both layouts have
    // to settle before routing on anything else, so it is stated once here instead of
    // each of them re-deriving "not `null` and not `current`" and eventually getting
    // it differently wrong.
    get vaultRefused() {
      return vaultStatus !== null && vaultStatus.state !== 'current'
    },
    get isUnlocked() {
      return isUnlocked
    },
    changePassword,
    checkConfigured: doCheckConfigured,
    lock,
    retryCheck,
    setup,
    unlock,
  }
}

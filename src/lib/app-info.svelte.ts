import { invoke } from '@tauri-apps/api/core'
import { errorToMessage } from '$lib/utils/error'
import { getSettledValue } from '$lib/utils/promise'

// The backend owns these values: it reads them from the packaged app, which is the
// same source the window title and the installer use. Keeping them here instead of
// importing `package.json` means the frontend cannot drift from what was actually
// built.
let name = $state('')
let version = $state('')
let error: string | null = $state(null)
// The first caller starts the request; every later caller — in this route or any
// other — gets this same reference and reads the state above. The backend is asked
// exactly once for the lifetime of the app.
let pending: Promise<void> | null = null

async function loadAppInfo() {
  const errors: string[] = []
  const [nameResult, versionResult] = await Promise.allSettled([
    invoke<string>('get_app_name'),
    invoke<string>('get_app_version'),
  ])
  const settledValueOptions = {
    fallback: '',
    onerror: (reason: unknown) => {
      errors.push(errorToMessage(reason))
    },
  }

  name = getSettledValue(nameResult, settledValueOptions)
  version = getSettledValue(versionResult, settledValueOptions)

  error = errors.length > 0 ? errors.join('; ') : null
}

/**
 * The app's name and version as the backend reports them. The request starts on the
 * first call — the root layout makes it while the app is booting — and the getters
 * stay reactive everywhere they are read. Every subsequent call returns the same
 * store and never invokes the backend again.
 */
export function useAppInfo() {
  const load = () => {
    if (!pending) pending = loadAppInfo()
  }

  return {
    get name() {
      return name
    },
    get version() {
      return version
    },
    get error() {
      return error
    },
    load,
  }
}

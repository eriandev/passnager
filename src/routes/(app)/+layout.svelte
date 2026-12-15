<script lang="ts">
  import { page } from '$app/state'
  import type { RouteId } from '$app/types'
  import { useAuth } from '#lib/auth.svelte.ts'
  import { useAppInfo } from '#lib/app-info.svelte.ts'
  import Loading from '#/components/loading.svelte'
  import Sidebar from '#/components/sidebar.svelte'
  import { useNavigation } from '#lib/navigation.svelte.ts'
  import CheckError from '#/components/check-error.svelte'

  const auth = useAuth()
  const appInfo = useAppInfo()
  const navigate = useNavigation()

  let { children } = $props()

  let currentPath = $derived(page.url.pathname)

  function handleLock() {
    void auth.lock()
  }

  function handleNavigate(path: string) {
    navigate.goto(`/(app)${path}` as RouteId)
  }

  function handleRetry() {
    void auth.retryCheck()
  }

  $effect(() => {
    // A refused vault first, because nothing below it can be answered: `isConfigured`
    // is `null` and stays `null`. Without this, arriving here by URL — which is
    // possible in a single-page app — rendered nothing and left the user on a blank
    // window with no route out of it.
    if (auth.vaultRefused) {
      navigate.goto('/unsupported')
      return
    }

    // `null` is "the check has not answered yet", and it is not the same as
    // `false`: `!null === true`, so reading it as unconfigured redirected to
    // `/setup` while the query was still in flight — and `/setup` has no way back
    // to `/unlock`, so a slow answer was enough to strand the user there until
    // they restarted the app. Waiting is the whole fix.
    if (auth.isConfigured === null) return

    if (!auth.isConfigured) navigate.goto('/setup')
    else if (!auth.isUnlocked) navigate.goto('/unlock')
  })
</script>

{#if auth.configuredError}
  <CheckError message={auth.configuredError} onretry={handleRetry} />
{:else if auth.isConfigured && auth.isUnlocked}
  <div class="flex h-screen">
    <Sidebar
      {currentPath}
      name={appInfo.name}
      version={appInfo.version}
      onlock={handleLock}
      onnavigate={handleNavigate}
    />
    <main class="flex-1 overflow-auto p-6 pt-12">
      {@render children()}
    </main>
  </div>
{:else if !auth.vaultRefused}
  <!--
    Anything that is not an unlocked vault and not a failure to read it: the check
    is still in flight, or it answered "not configured" and `/setup` is on its way.
    Spinning is the honest thing to show for both. Rendering nothing instead left a
    blank window on every slow answer.
  -->
  <main class="grid h-screen w-full place-items-center">
    <Loading />
  </main>
{/if}

<script lang="ts">
  import { useAuth } from '#lib/auth.svelte.ts'
  import { useNavigation } from '#lib/navigation.svelte.ts'
  import CheckError from '#/components/check-error.svelte'
  import Loading from '#/components/loading.svelte'

  const auth = useAuth()
  const navigate = useNavigation()

  function handleRetry() {
    void auth.retryCheck()
  }

  $effect(() => {
    if (auth.vaultRefused) {
      navigate.goto('/unsupported')
      return
    }

    if (auth.isConfigured === null) return

    if (!auth.isConfigured) {
      navigate.goto('/setup')
    } else if (!auth.isUnlocked) {
      navigate.goto('/unlock')
    } else {
      navigate.goto('/(app)/passwords')
    }
  })
</script>

{#if auth.configuredError}
  <CheckError message={auth.configuredError} onretry={handleRetry} />
{:else}
  <main class="grid h-screen w-full place-items-center">
    <Loading />
  </main>
{/if}

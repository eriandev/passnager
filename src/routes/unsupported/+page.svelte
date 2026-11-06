<script lang="ts">
  import { useAuth } from '$lib/auth.svelte'
  import Icon from '@/components/icon.svelte'
  import { useNavigation } from '$lib/navigation.svelte'
  import Loading from '@/components/loading.svelte'
  import type { VaultStatus } from '$lib/types'

  const auth = useAuth()
  const navigate = useNavigation()

  let status = $derived(auth.vaultStatus)

  /** A vault this build will not open, and what to tell someone about it. */
  interface Refusal {
    advice: string
    title: string
    body: string
    path: string
  }

  /**
   * What to say about this vault, per state.
   *
   * A switch over the union rather than nested ternaries in the template, because
   * the two states need genuinely different advice and it is opposite advice: an old
   * vault is fixed by going *back*, a new one by coming *forward*. Deduplicated into
   * one "wrong version" message, someone with a new vault would read instructions to
   * downgrade — the one thing that cannot help them.
   *
   * No version numbers on purpose. The number in the payload is the schema version,
   * which is not what anyone comparing builds is looking at, and printing it invites
   * the reading that it can be typed somewhere to fix this.
   */
  function describe(vault: Exclude<VaultStatus, { state: 'current' }>): Refusal {
    switch (vault.state) {
      case 'needsMigration':
        return {
          title: 'This vault needs migrating',
          body: 'The database was written by a version of Passnager from before the app tracked database versions, so this build cannot tell what shape it is in and will not change it. Nothing has been modified.',
          advice:
            'Your vault is not lost. Open it with an older version of Passnager to export what is in it, then set up a new vault with this version.',
          path: vault.path,
        }
      case 'fromTheFuture':
        return {
          title: 'This vault is newer than this version of Passnager',
          body: 'The database was written by a newer version of Passnager, so this build will not open it and will not change it. Nothing has been modified.',
          advice: 'Update Passnager to a newer version and start it again.',
          path: vault.path,
        }
    }
  }

  // Narrowed in one place so the template has a single value to test. Deciding
  // "refused" and reaching for `status.path` separately is what let the two drift
  // out of agreement with the type.
  let refusal = $derived(status && status.state !== 'current' ? describe(status) : null)

  /**
   * Reachable by URL, not only by the router, so it has to be able to leave. Without
   * this, a stale history entry or a typed URL parks the app on a page describing a
   * problem it no longer has, with no way off but the back button.
   */
  $effect(() => {
    if (status?.state === 'current') navigate.goto('/')
  })
</script>

<main class="grid h-screen w-full place-items-center px-4">
  {#if !refusal}
    <Loading />
  {:else}
    <section class="flex w-full max-w-lg flex-col items-center gap-4 text-center">
      <Icon name="warning" size={32} class="text-foreground-alt" />
      <h1 class="text-lg font-semibold tracking-tight">{refusal.title}</h1>
      <p class="text-sm text-pretty text-foreground-alt">{refusal.body}</p>
      <p class="text-sm text-pretty text-foreground-alt">{refusal.advice}</p>

      <!--
        The path is shown, not acted on, and there is no button on this screen. That
        is the decision: it is the one place someone might be tempted to "clear the
        vault" to get past it, and this app cannot recreate a vault from nothing but
        its own word that one exists. It can be opened by an older build or copied
        somewhere safe, so knowing where it is is worth having and being able to
        destroy it from here is not. The text is selectable for the same reason — and
        there is no copy button either, because `copy_to_clipboard` sits behind the
        session and there is no session here.
      -->
      <div
        class="grid w-full justify-items-center gap-y-2 rounded-lg border border-dark-10 bg-background-alt px-3 py-2 text-left"
      >
        <span class="text-xs text-muted-foreground">Database file</span>
        <code class="font-mono text-xs break-all text-foreground-alt select-all">{refusal.path}</code>
      </div>

      <p class="text-xs text-muted-foreground">
        Do not delete or move this file. Passnager cannot recover a vault it no longer has.
      </p>
    </section>
  {/if}
</main>

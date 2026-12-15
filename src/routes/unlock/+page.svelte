<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { useAuth } from '#lib/auth.svelte.ts'
  import Logo from '#/components/logo.svelte'
  import Button from '#/components/button.svelte'
  import { useAppInfo } from '#lib/app-info.svelte.ts'
  import { useNavigation } from '#lib/navigation.svelte.ts'
  import SecretInput from '#/components/input-secret.svelte'

  const auth = useAuth()
  const appInfo = useAppInfo()
  const navigate = useNavigation()

  let error = $state('')
  let password = $state('')
  let loading = $state(false)
  let submitLabel = $derived(loading ? 'Unlocking...' : 'Unlock')

  async function handleSubmit(e: Event) {
    e.preventDefault()
    error = ''

    if (!password) {
      error = 'Enter the master password'
      return
    }

    loading = true
    const success = await auth.unlock(password)
    loading = false

    if (success) {
      toast.success('Vault unlocked')
      navigate.goto('/(app)/passwords')
    } else {
      error = 'Incorrect master password'
    }
  }
</script>

<main class="grid min-h-screen w-full place-items-center px-4">
  <article
    class="flex w-full max-w-md flex-col gap-4 rounded-2xl border border-neutral-90 bg-neutral-100 px-2 py-4 shadow-lg"
  >
    <form class="grid gap-y-8 p-4" onsubmit={handleSubmit}>
      <header class="grid justify-center gap-y-1">
        <Logo size={64} name={appInfo.name} orientation="vertical" />
        <p class="text-sm text-neutral-30">Enter your master password to unlock</p>
      </header>

      <section class="grid gap-y-4">
        <SecretInput
          id="password"
          autocomplete="off"
          bind:value={password}
          containerClass="bg-neutral-110"
          placeholder="Master password"
          disabled={loading}
        />

        <span class={['min-h-4 text-xs font-bold text-destructive', { invisible: !error }]}>
          {error}
        </span>

        <Button type="submit" disabled={loading} class="w-full">
          {submitLabel}
        </Button>
      </section>
    </form>
  </article>
</main>

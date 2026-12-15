<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { useAuth } from '#lib/auth.svelte.ts'
  import Logo from '#/components/logo.svelte'
  import Button from '#/components/button.svelte'
  import { useAppInfo } from '#lib/app-info.svelte.ts'
  import { PASSWORD_MIN_CHARS } from '#lib/consts.ts'
  import { useNavigation } from '#lib/navigation.svelte.ts'
  import SecretInput from '#/components/input-secret.svelte'

  const auth = useAuth()
  const appInfo = useAppInfo()
  const navigate = useNavigation()

  let error = $state('')
  let password = $state('')
  let loading = $state(false)
  let confirmPassword = $state('')

  async function handleSubmit(e: Event) {
    e.preventDefault()
    error = ''

    // Counted the way the backend counts, not with `.length`: that counts UTF-16
    // code units, so a passphrase of emoji would pass this check, be refused by
    // `setup_master_password`, and surface as "Failed to configure master
    // password". `Array.from` walks code points, which is what Rust's `chars()`
    // counts on the other side.
    if (Array.from(password).length < PASSWORD_MIN_CHARS) {
      error = `Password must be at least ${PASSWORD_MIN_CHARS} characters`
      return
    }

    if (password !== confirmPassword) {
      error = 'Passwords do not match'
      return
    }

    loading = true
    const success = await auth.setup(password)
    loading = false

    if (success) {
      toast.success('Master password configured')
      navigate.goto('/(app)/passwords')
    } else {
      error = 'Failed to configure master password'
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
        <div class="flex flex-col items-start gap-y-3">
          <SecretInput
            id="new-password"
            autocomplete="off"
            bind:value={password}
            containerClass="bg-neutral-110"
            placeholder="At least {PASSWORD_MIN_CHARS} characters"
            disabled={loading}
          />

          <SecretInput
            autocomplete="off"
            id="confirm-new-password"
            bind:value={confirmPassword}
            containerClass="bg-neutral-110"
            placeholder="Repeat the password"
            disabled={loading}
          />
        </div>

        <span class={['min-h-4 text-xs font-bold text-destructive', { invisible: !error }]}>
          {error}
        </span>

        <Button type="submit" disabled={loading} class="w-full">
          {loading ? 'Setting up...' : 'Set master password'}
        </Button>
      </section>
    </form>
  </article>
</main>

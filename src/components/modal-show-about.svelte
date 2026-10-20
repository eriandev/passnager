<script lang="ts">
  import { onMount } from 'svelte'
  import { AlertDialog } from 'bits-ui'
  import { invoke } from '@tauri-apps/api/core'
  import LockKey from 'phosphor-svelte/lib/LockKeyIcon'
  import Modal from '@/components/modal.svelte'

  let appName = $state('')
  let appVersion = $state('')

  let { open = $bindable(false) } = $props()

  onMount(() => {
    Promise.all([invoke<string>('get_app_version'), invoke<string>('get_app_name')]).then(([version, name]) => {
      appVersion = version
      appName = name
    })
  })
</script>

<Modal bind:open>
  <div class="grid gap-y-6 w-full place-items-center p-4">
    <section class="flex w-full max-w-md flex-col items-center gap-6 text-center">
      <header class="flex flex-col items-center gap-3">
        <div
          class="flex size-16 items-center justify-center rounded-2xl bg-linear-to-br from-primary to-secondary text-contrast"
        >
          <LockKey class="size-8" />
        </div>
        <hgroup class="grid gap-y-1">
          <h1 class="text-2xl font-bold text-foreground">{appName}</h1>
          <p class="text-sm text-foreground-alt">v{appVersion}</p>
        </hgroup>
      </header>

      <article class="flex flex-col gap-2 text-sm">
        <p>Desktop password manager</p>
        <div>
          <p class="text-xs text-muted-foreground">Passwords are encrypted locally with Argon2id + AES-256-GCM.</p>
          <p class="text-xs text-muted-foreground">Nothing is sent to the Internet.</p>
        </div>
      </article>
    </section>

    <section class="w-full">
      <AlertDialog.Cancel type="button" class="btn secondary">Close</AlertDialog.Cancel>
    </section>
  </div>
</Modal>

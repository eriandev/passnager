<script lang="ts">
  import { AlertDialog } from 'bits-ui'
  import Logo from '#/components/logo.svelte'
  import Modal from '#/components/modal.svelte'
  import { useAppInfo } from '#lib/app-info.svelte.ts'

  const appInfo = useAppInfo()

  let { open = $bindable(false) } = $props()
</script>

<Modal bind:open>
  <div class="grid w-full place-items-center gap-y-6 p-4">
    <section class="flex w-full max-w-md flex-col items-center gap-6 text-center">
      <header class="flex flex-col items-center gap-3">
        <Logo size={64} name={appInfo.name} version={appInfo.version} orientation="vertical" />
      </header>

      <article class="flex flex-col gap-2 text-sm">
        <p class="font-semibold">Desktop password manager</p>
        <div class="text-xs text-neutral-30">
          <p>Passwords are encrypted locally with Argon2id + AES-256-GCM.</p>
          <p>Nothing is sent to the Internet.</p>
        </div>
      </article>
    </section>

    <section class="w-full">
      <AlertDialog.Cancel type="button" class="btn secondary">Close</AlertDialog.Cancel>
    </section>
  </div>
</Modal>

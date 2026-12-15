<script lang="ts">
  import { useAuth } from '#lib/auth.svelte.ts'
  import Icon from '#/components/icon.svelte'
  import Button from '#/components/button.svelte'
  import { useAppInfo } from '#lib/app-info.svelte.ts'
  import ModalUpdateMaster from '#/components/modal-update-master.svelte'

  const auth = useAuth()
  const info = useAppInfo()
  let showUpdateMaster = $state(false)
</script>

<section class="grid w-full gap-y-6 rounded-xl bg-neutral-95 p-6">
  <div class="flex items-center justify-between pb-6">
    <div class="flex items-center gap-x-3">
      <div class="grid size-10 place-items-center rounded-lg bg-neutral-80">
        <Icon name="admin-panel-settings" size={24} class="text-primary-30" />
      </div>
      <div class="grid">
        <strong class="text-xl text-neutral-20">Account & Master Password</strong>
        <span class="text-xs text-neutral-30">Cryptographic master keys</span>
      </div>
    </div>
    <div class="flex items-center gap-x-1.5 text-xs font-semibold text-primary-30">
      <span class="block size-2 rounded-full bg-primary-30"></span>
      <span>{info.runtime?.crypto.cipher}</span>
    </div>
  </div>

  <div class="flex items-center justify-between rounded-lg bg-neutral-120 p-4">
    <div class="flex items-center gap-x-3">
      <div class="grid size-9 place-items-center rounded-lg bg-neutral-95">
        <Icon name="key" size={22} class="text-neutral-30" />
      </div>
      <div class="grid gap-y-0.5">
        <strong class="font-semibold text-neutral-10">Master Password</strong>
        <span class="text-xs text-neutral-30">{info.runtime?.crypto.kdf}, 64 MiB, 3 iterations</span>
      </div>
    </div>
    <div>
      <Button class="flex gap-x-1 text-primary" onclick={() => (showUpdateMaster = true)}>
        <Icon name="lock-reset" size={22} />
        Change Master Password
      </Button>
    </div>
  </div>
</section>

<ModalUpdateMaster bind:open={showUpdateMaster} onchange={auth.changePassword} />

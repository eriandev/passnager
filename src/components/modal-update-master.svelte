<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { AlertDialog } from 'bits-ui'
  import Modal from '@/components/modal.svelte'
  import { PASSWORD_MIN_CHARS } from '$lib/consts'
  import PasswordInput from '@/components/password-input.svelte'
  import type { ModalUpdateMasterPasswordProps } from '@/components/types'

  let { open = $bindable(false), onchange }: ModalUpdateMasterPasswordProps = $props()

  let formOld = $state('')
  let formNew = $state('')
  let formError = $state('')
  let formConfirm = $state('')
  let submitting = $state(false)

  const actionLabel = $derived(submitting ? 'Changing...' : 'Change password')

  $effect(() => {
    if (open) {
      formError = ''
      formOld = ''
      formNew = ''
      formConfirm = ''
    }
  })

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault()

    if (submitting) return
    formError = ''

    if (!formOld) {
      formError = 'Enter the current master password'
      return
    }
    // Counted in code points, the way the backend counts: `.length` counts
    // UTF-16 code units, so a passphrase of emoji would pass this check and be
    // refused by `change_master_password`.
    if (Array.from(formNew).length < PASSWORD_MIN_CHARS) {
      formError = `New password must be at least ${PASSWORD_MIN_CHARS} characters`
      return
    }
    if (formNew !== formConfirm) {
      formError = 'Passwords do not match'
      return
    }

    submitting = true
    const success = await onchange(formOld, formNew)
    submitting = false

    if (success) {
      toast.success('Master password changed')
      open = false
    } else {
      formError = 'Failed to change master password'
    }
  }
</script>

<Modal bind:open title="Change master password">
  <form onsubmit={handleSubmit} class="grid gap-y-4">
    <section class="flex flex-col gap-y-4 text-sm font-medium text-neutral-10">
      <div class="grid gap-y-1">
        <label for="change-pass-current">Current password</label>
        <PasswordInput id="change-pass-current" autocomplete="off" bind:value={formOld} disabled={submitting} />
      </div>

      <div class="grid gap-y-1">
        <label for="change-pass-new">New password</label>
        <PasswordInput
          id="change-pass-new"
          autocomplete="off"
          bind:value={formNew}
          placeholder="At least {PASSWORD_MIN_CHARS} characters"
          disabled={submitting}
        />
      </div>

      <div class="grid gap-y-1">
        <label for="change-pass-confirm">Confirm new password</label>
        <PasswordInput
          id="change-pass-confirm"
          autocomplete="off"
          bind:value={formConfirm}
          placeholder="Repeat the new password"
          disabled={submitting}
        />
      </div>
    </section>

    <span class={['min-h-4 text-xs font-bold text-destructive', { invisible: !formError }]}>
      {formError}
    </span>

    <section class="flex justify-end gap-x-3">
      <AlertDialog.Cancel type="button" class="btn secondary" disabled={submitting}>Cancel</AlertDialog.Cancel>
      <AlertDialog.Action type="submit" class="btn primary" disabled={submitting}>
        {actionLabel}
      </AlertDialog.Action>
    </section>
  </form>
</Modal>

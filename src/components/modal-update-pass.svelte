<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { AlertDialog } from 'bits-ui'
  import Input from '#/components/input.svelte'
  import Modal from '#/components/modal.svelte'
  import Select from '#/components/select.svelte'
  import { categoryLabel } from '#lib/category.svelte.ts'
  import { URL_MAX_CHARS, USERNAME_MAX_CHARS } from '#lib/consts.ts'
  import type { ModalUpdatePasswordProps } from '#/components/types.ts'

  let { open = $bindable(false), entry = null, onupdate, categories }: ModalUpdatePasswordProps = $props()

  let formUrl = $state('')
  let formError = $state('')
  let formUsername = $state('')
  let formPassword = $state('')
  let submitting = $state(false)
  let formCategoryId = $state<string | null>(null)

  const actionLabel = $derived(submitting ? 'Saving...' : 'Save changes')
  const categoryItems = $derived([
    { label: 'No category', value: '' },
    ...categories.map((cate) => ({ label: categoryLabel(cate), value: cate.id })),
  ])

  $effect(() => {
    if (open && entry) {
      formError = ''
      formPassword = ''
      formUrl = entry.url
      formUsername = entry.username
      formCategoryId = entry.categoryId
    }
  })

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault()

    if (submitting) return
    formError = ''

    if (!entry) return
    if (!formUsername.trim()) {
      formError = 'Username is required'
      return
    }
    if (Array.from(formUsername).length > USERNAME_MAX_CHARS) {
      formError = `Username must be ${USERNAME_MAX_CHARS} characters or fewer`
      return
    }
    if (!formUrl.trim()) {
      formError = 'URL is required'
      return
    }
    if (Array.from(formUrl).length > URL_MAX_CHARS) {
      formError = `URL must be ${URL_MAX_CHARS} characters or fewer`
      return
    }

    submitting = true
    try {
      await onupdate(entry.id, {
        url: formUrl.trim(),
        categoryId: formCategoryId,
        username: formUsername.trim(),
        password: formPassword || null,
      })
      toast.success('Password updated')
      open = false
    } catch (err) {
      formError = String(err)
    } finally {
      submitting = false
    }
  }
</script>

<Modal bind:open title="Update password">
  <form onsubmit={handleSubmit} class="grid gap-y-4">
    <section class="flex flex-col gap-y-4 text-sm font-medium text-neutral-10">
      <div class="grid gap-y-1">
        <label for="update-pass-username">Username</label>
        <Input type="text" id="update-pass-username" bind:value={formUsername} placeholder="user@example.com" />
      </div>

      <div class="grid gap-y-1">
        <label for="update-pass-password">New password (leave empty to keep current)</label>
        <Input
          type="password"
          id="update-pass-password"
          bind:value={formPassword}
          placeholder="Leave empty to keep current"
        />
      </div>

      <div class="grid gap-y-1">
        <label for="update-pass-url">URL</label>
        <Input type="url" id="update-pass-url" bind:value={formUrl} placeholder="https://example.com/login" />
      </div>

      <div class="grid gap-y-1">
        <label for="update-pass-category">Category</label>
        <Select
          items={categoryItems}
          value={formCategoryId}
          id="update-pass-category"
          placeholder="No category"
          onValueChange={(v) => (formCategoryId = v)}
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

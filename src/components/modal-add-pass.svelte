<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { AlertDialog } from 'bits-ui'
  import Input from '#/components/input.svelte'
  import Modal from '#/components/modal.svelte'
  import Select from '#/components/select.svelte'
  import { categoryLabel } from '#lib/category.svelte.ts'
  import { URL_MAX_CHARS, USERNAME_MAX_CHARS } from '#lib/consts.ts'
  import type { ModalAddPasswordProps } from '#/components/types.ts'

  let { open = $bindable(false), onadd, categories }: ModalAddPasswordProps = $props()

  let formUrl = $state('')
  let formError = $state('')
  let formUsername = $state('')
  let formPassword = $state('')
  let submitting = $state(false)
  let formCategoryId = $state<string | null>(null)

  const actionLabel = $derived(submitting ? 'Adding...' : 'Create category')
  const categoryItems = $derived([
    { label: 'No category', value: '' },
    ...categories.map((cate) => ({ label: categoryLabel(cate), value: cate.id })),
  ])
  $effect(() => {
    if (open) {
      formUrl = ''
      formError = ''
      formUsername = ''
      formPassword = ''
      formCategoryId = null
    }
  })

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault()

    if (submitting) return
    formError = ''

    if (!formUsername.trim()) {
      formError = 'Username is required'
      return
    }
    if (!formPassword) {
      formError = 'Password is required'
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
      await onadd({
        url: formUrl.trim(),
        password: formPassword,
        categoryId: formCategoryId,
        username: formUsername.trim(),
      })
      toast.success('Password saved')
      open = false
    } catch (err) {
      formError = String(err)
    } finally {
      submitting = false
    }
  }
</script>

<Modal bind:open title="New Password">
  <form onsubmit={handleSubmit} class="grid gap-y-4">
    <section class="flex flex-col gap-y-4 text-sm font-medium text-neutral-10">
      <div class="grid gap-y-1">
        <label for="add-pass-username">Username</label>
        <Input type="text" id="add-pass-username" bind:value={formUsername} placeholder="user@example.com" />
      </div>

      <div class="grid gap-y-1">
        <label for="add-pass-password">Password</label>
        <Input type="password" id="add-pass-password" bind:value={formPassword} placeholder="Your password" />
      </div>

      <div class="grid gap-y-1">
        <label for="add-pass-url">URL</label>
        <Input type="url" id="add-pass-url" bind:value={formUrl} placeholder="https://example.com/login" />
      </div>

      <div class="grid gap-y-1">
        <label for="add-pass-category">Category</label>
        <Select
          id="add-pass-category"
          items={categoryItems}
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

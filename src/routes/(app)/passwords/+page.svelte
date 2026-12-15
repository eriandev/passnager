<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { invoke } from '@tauri-apps/api/core'
  import { useAuth } from '#lib/auth.svelte.ts'
  import Icon from '#/components/icon.svelte'
  import Alert from '#/components/alert.svelte'
  import Badge from '#/components/badge.svelte'
  import Button from '#/components/button.svelte'
  import Select from '#/components/select.svelte'
  import { usePasswords } from '#lib/password.svelte.ts'
  import CardSecret from '#/components/card-secret.svelte'
  import SearchInput from '#/components/input-search.svelte'
  import ModalAddPass from '#/components/modal-add-pass.svelte'
  import ModalUpdatePass from '#/components/modal-update-pass.svelte'
  import { categoryLabel, useCategories } from '#lib/category.svelte.ts'
  import type { EntryPasswordProps } from '#lib/types.ts'

  const auth = useAuth()
  const passwords = usePasswords()
  const categories = useCategories()

  let query = $state('')
  let deleting = $state(false)
  let deleteTargetId = $state('')
  let showAddModal = $state(false)
  let showUpdateModal = $state(false)
  let showDeleteAlert = $state(false)
  let filterCategory = $state<string | null>(null)
  let updatingEntry = $state<EntryPasswordProps | null>(null)

  const listLength = $derived(passwords.list.length)
  const searchTerm = $derived(query.trim().toLocaleLowerCase())
  const categoryItems = $derived([
    { label: 'All categories', value: '' },
    ...categories.list.map((c) => ({ label: categoryLabel(c), value: c.id })),
  ])
  const filtered = $derived(
    searchTerm
      ? passwords.list.filter(
          (entry) =>
            entry.username.toLocaleLowerCase().includes(searchTerm) ||
            entry.url.toLocaleLowerCase().includes(searchTerm),
        )
      : passwords.list,
  )
  const feedbackMessage = $derived.by(() => {
    if (passwords.loading) return 'Loading...'
    if (passwords.list.length === 0)
      return filterCategory ? 'No passwords in this category' : 'No passwords saved yet. Add one!'
    if (filtered.length === 0) return 'No results found'
  })

  $effect(() => {
    if (auth.isUnlocked) {
      Promise.allSettled([
        categories.load(),
        passwords.load(filterCategory).then((ok) => {
          if (!ok) toast.error('Failed to load passwords')
        }),
      ])
    }
  })

  function openAdd() {
    showAddModal = true
  }

  function openUpdate(entry: EntryPasswordProps) {
    updatingEntry = entry
    showUpdateModal = true
  }

  function confirmDelete(id: string) {
    deleteTargetId = id
    showDeleteAlert = true
  }

  async function handleCopySecret(id: string) {
    try {
      const decrypted = await passwords.decrypt(id)
      await invoke('copy_to_clipboard', { text: decrypted })
      toast.success('Password copied to clipboard')
    } catch {
      toast.error('Failed to copy password')
    }
  }

  async function handleCopyUsername(username: string) {
    try {
      await invoke('copy_to_clipboard', { text: username })
      toast.success('Username copied to clipboard')
    } catch {
      toast.error('Failed to copy username')
    }
  }

  async function handleDelete() {
    if (!deleteTargetId || deleting) return

    // The id is read into a local before the await. Reading it afterwards would
    // pick up whatever the dialog was pointed at in the meantime, so the row that
    // got deleted and the row that was confirmed could be two different rows.
    const id = deleteTargetId
    deleting = true

    try {
      await passwords.remove(id)
      // Only once the row is gone: while it is still there, a second confirm would
      // be a second request against the same row.
      deleteTargetId = ''
      toast.success('Password deleted')
      showDeleteAlert = false
    } catch {
      toast.error('Failed to delete password')
    } finally {
      deleting = false
    }
  }
</script>

<div class="relative mx-auto flex min-h-full max-w-7xl flex-col gap-y-6">
  <header class="flex items-center justify-between">
    <div class="flex items-center gap-x-3">
      <h1 class="text-4xl font-bold text-neutral-20">Passwords</h1>
      {#if passwords.list.length > 0}
        <Badge variant="primary" shape="round" label="{passwords.list.length} item{listLength > 1 ? 's' : ''}" />
      {/if}
    </div>
  </header>

  <section class="flex items-center gap-3">
    <div class="min-w-0 flex-1">
      <SearchInput bind:value={query} placeholder="Search by username or URL" />
    </div>
    <div class="w-52 shrink-0">
      <Select items={categoryItems} placeholder="All categories" onValueChange={(v) => (filterCategory = v)} />
    </div>
  </section>

  <section class={['relative mb-5 w-full flex-1', { 'grid place-items-center': Boolean(feedbackMessage) }]}>
    {#if feedbackMessage}
      <div class="grid h-full place-content-center text-neutral-30">{feedbackMessage}</div>
    {:else}
      <div class="flex flex-col gap-y-2">
        {#each filtered as entry (entry.id)}
          <CardSecret
            {entry}
            onupdate={openUpdate}
            ondelete={confirmDelete}
            categories={categories.list}
            oncopysecret={handleCopySecret}
            oncopyusername={handleCopyUsername}
          />
        {/each}
      </div>
    {/if}
  </section>

  <footer class="sticky bottom-2 z-30 mx-auto w-full">
    <Button onclick={openAdd} class="flex gap-x-2">
      <Icon name="add" size={20} />
      Add password
    </Button>
  </footer>
</div>

<ModalAddPass bind:open={showAddModal} onadd={passwords.add} categories={categories.list} />
<ModalUpdatePass
  bind:open={showUpdateModal}
  entry={updatingEntry}
  onupdate={passwords.update}
  categories={categories.list}
/>
<Alert
  title="Delete password"
  bind:open={showDeleteAlert}
  description={['Are you sure you want to delete this password?', 'This action cannot be undone']}
  actions={[
    { label: 'Cancel' },
    {
      label: 'Delete',
      variant: 'danger',
      disabled: deleting,
      action: handleDelete,
    },
  ]}
/>

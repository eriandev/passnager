<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { invoke } from '@tauri-apps/api/core'
  import { useAuth } from '#lib/auth.svelte.ts'
  import { useNotes } from '#lib/note.svelte.ts'
  import Icon from '#/components/icon.svelte'
  import Alert from '#/components/alert.svelte'
  import Badge from '#/components/badge.svelte'
  import Button from '#/components/button.svelte'
  import Select from '#/components/select.svelte'
  import CardNote from '#/components/card-note.svelte'
  import SearchInput from '#/components/input-search.svelte'
  import ModalAddNote from '#/components/modal-add-note.svelte'
  import ModalUpdateNote from '#/components/modal-update-note.svelte'
  import { categoryLabel, useCategories } from '#lib/category.svelte.ts'
  import type { EntryNoteProps } from '#lib/types.ts'

  const auth = useAuth()
  const notes = useNotes()
  const categories = useCategories()

  let query = $state('')
  let deleting = $state(false)
  let deleteTargetId = $state('')
  let showAddModal = $state(false)
  let showUpdateModal = $state(false)
  let showDeleteAlert = $state(false)
  let filterCategory = $state<string | null>(null)
  let updatingEntry = $state<EntryNoteProps | null>(null)

  const listLength = $derived(notes.list.length)
  const searchTerm = $derived(query.trim().toLocaleLowerCase())
  const categoryItems = $derived([
    { label: 'All categories', value: '' },
    ...categories.list.map((c) => ({ label: categoryLabel(c), value: c.id })),
  ])
  const filtered = $derived(
    searchTerm ? notes.list.filter((entry) => entry.title.toLocaleLowerCase().includes(searchTerm)) : notes.list,
  )
  const feedbackMessage = $derived.by(() => {
    if (notes.loading) return 'Loading...'
    if (notes.list.length === 0) return filterCategory ? 'No notes in this category' : 'No notes saved yet. Add one!'
    if (filtered.length === 0) return 'No results found'
  })

  $effect(() => {
    if (auth.isUnlocked) {
      Promise.allSettled([
        categories.load(),
        notes.load(filterCategory).then((ok) => {
          if (!ok) toast.error('Failed to load notes')
        }),
      ])
    } else {
      notes.wipe()
    }
  })

  function openAdd() {
    showAddModal = true
  }

  function openUpdate(entry: EntryNoteProps) {
    updatingEntry = entry
    showUpdateModal = true
  }

  function confirmDelete(id: string) {
    deleteTargetId = id
    showDeleteAlert = true
  }

  async function handleCopy(id: string) {
    try {
      const plain = await notes.content(id)
      await invoke('copy_to_clipboard', { text: plain })
      toast.success('Note copied to clipboard')
    } catch {
      toast.error('Failed to copy note')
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
      await notes.remove(id)
      // Only once the row is gone: while it is still there, a second confirm would
      // be a second request against the same row.
      deleteTargetId = ''
      toast.success('Note deleted')
      showDeleteAlert = false
    } catch {
      toast.error('Failed to delete note')
    } finally {
      deleting = false
    }
  }
</script>

<div class="relative mx-auto flex min-h-full max-w-7xl flex-col gap-y-6">
  <header class="flex items-center justify-between">
    <div class="flex items-center gap-x-3">
      <h1 class="text-4xl font-bold text-neutral-20">Notes</h1>
      {#if notes.list.length > 0}
        {@const label = notes.list.length + ' item' + (listLength > 1 ? 's' : '')}
        <Badge variant="primary" shape="round" {label} />
      {/if}
    </div>
  </header>

  <section class="flex items-center gap-3">
    <div class="min-w-0 flex-1">
      <SearchInput bind:value={query} placeholder="Search by title" />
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
          <CardNote
            {entry}
            oncopy={handleCopy}
            onupdate={openUpdate}
            ondelete={confirmDelete}
            categories={categories.list}
          />
        {/each}
      </div>
    {/if}
  </section>

  <footer class="sticky bottom-2 z-30 mx-auto w-full">
    <Button onclick={openAdd} class="flex gap-x-2">
      <Icon name="add" size={20} />
      Add note
    </Button>
  </footer>
</div>

<ModalAddNote bind:open={showAddModal} onadd={notes.add} categories={categories.list} />
<ModalUpdateNote
  bind:open={showUpdateModal}
  entry={updatingEntry}
  onupdate={notes.update}
  categories={categories.list}
/>
<Alert
  title="Delete note"
  bind:open={showDeleteAlert}
  description={['Are you sure you want to delete this note?', 'This action cannot be undone']}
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

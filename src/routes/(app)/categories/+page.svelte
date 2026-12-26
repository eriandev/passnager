<script lang="ts">
  import { toast } from 'svelte-sonner'
  import { useAuth } from '#lib/auth.svelte.ts'
  import Icon from '#/components/icon.svelte'
  import Badge from '#/components/badge.svelte'
  import Input from '#/components/input.svelte'
  import Alert from '#/components/alert.svelte'
  import Button from '#/components/button.svelte'
  import { useCategories } from '#lib/category.svelte.ts'
  import CategoryCard from '#/components/card-category.svelte'
  import ModalAddCate from '#/components/modal-add-cate.svelte'
  import ModalUpdateCate from '#/components/modal-update-cate.svelte'
  import type { EntryCategoryProps } from '#lib/types.ts'

  const auth = useAuth()
  const categories = useCategories()

  let query = $state('')
  let deleting = $state(false)
  let deleteTargetId = $state('')
  let showAddModal = $state(false)
  let showUpdateModal = $state(false)
  let showDeleteAlert = $state(false)
  let updatingEntry = $state<EntryCategoryProps | null>(null)

  const listLength = $derived(categories.list.length)
  const searchTerm = $derived(query.trim().toLocaleLowerCase())
  const filtered = $derived(
    searchTerm
      ? categories.list.filter((entry) => entry.name.toLocaleLowerCase().includes(searchTerm))
      : categories.list,
  )
  const feedbackMessage = $derived.by(() => {
    if (categories.loading) return 'Loading...'
    if (categories.list.length === 0) return 'No notes saved yet. Add one!'
    if (filtered.length === 0) return 'No results found'
  })

  $effect(() => {
    if (auth.isUnlocked) {
      categories.load().then((ok) => {
        if (!ok) toast.error('Failed to load categories')
      })
    }
  })

  function openAdd() {
    showAddModal = true
  }

  function openUpdate(entry: EntryCategoryProps) {
    updatingEntry = entry
    showUpdateModal = true
  }

  function confirmDelete(id: string) {
    deleteTargetId = id
    showDeleteAlert = true
  }

  async function handleDelete() {
    if (!deleteTargetId || deleting) return

    // The id is read into a local before the await. Reading it afterwards would
    // pick up whatever the dialog was pointed at in the meantime, so the row that
    // got deleted and the row that was confirmed could be two different rows.
    const id = deleteTargetId
    deleting = true

    try {
      await categories.remove(id)
      // Only once the row is gone: while it is still there, a second confirm would
      // be a second request against the same row.
      deleteTargetId = ''
      toast.success('Category deleted')
      showDeleteAlert = false
    } catch {
      toast.error('Failed to delete category')
    } finally {
      deleting = false
    }
  }
</script>

<div class="mx-auto grid h-full max-w-7xl grid-rows-[repeat(2,fit-content(100%))_minmax(0,1fr)] gap-y-6">
  <header class="flex items-center justify-between">
    <div class="flex items-center gap-x-3">
      <h1 class="text-4xl font-bold text-neutral-20">Categories</h1>
      {#if categories.list.length > 0}
        {@const label = categories.list.length + ' item' + (listLength > 1 ? 's' : '')}
        <Badge variant="primary" shape="round" {label} />
      {/if}
    </div>
  </header>

  <section class="flex items-center gap-3">
    <div class="min-w-0 flex-1">
      <Input bind:value={query} placeholder="Search by category name" />
    </div>
  </section>

  <section class={['relative mb-5 w-full flex-1', { 'grid place-items-center': Boolean(feedbackMessage) }]}>
    {#if feedbackMessage}
      <div class="grid h-full place-content-center text-neutral-30">{feedbackMessage}</div>
    {:else}
      <div class="flex flex-col gap-y-2">
        {#each filtered as entry (entry.id)}
          <CategoryCard {entry} onupdate={openUpdate} ondelete={confirmDelete} />
        {/each}
      </div>
    {/if}
  </section>

  <footer class="sticky bottom-2 z-30 mx-auto w-full">
    <Button onclick={openAdd} class="flex gap-x-2">
      <Icon name="add" size={20} />
      Add category
    </Button>
  </footer>
</div>

<ModalAddCate bind:open={showAddModal} onadd={categories.add} />
<ModalUpdateCate bind:open={showUpdateModal} entry={updatingEntry} onupdate={categories.update} />
<Alert
  title="Delete category"
  bind:open={showDeleteAlert}
  description={['Are you sure?', 'Associated passwords will not be deleted, they will just lose the category']}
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

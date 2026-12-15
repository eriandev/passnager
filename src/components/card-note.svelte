<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import { NOTE_DEFAULT_COLOR } from '#lib/consts.ts'
  import { categoryLabel } from '#lib/category.svelte.ts'
  import CardAction from '#/components/card-action.svelte'
  import type { CardNoteProps } from '#/components/types.ts'

  const actions = [
    {
      icon: 'copy',
      title: 'Copy note',
      action: () => copyNote(),
    },
    {
      icon: 'edit',
      title: 'Update',
      action: () => onupdate(entry),
    },
    {
      icon: 'trash',
      title: 'Delete',
      action: () => ondelete(entry.id),
    },
  ] as const

  let { entry, onupdate, ondelete, oncopy, categories }: CardNoteProps = $props()

  const category = $derived(categories.find((c) => c.id === entry.categoryId))

  async function copyNote() {
    await oncopy(entry.id)
  }
</script>

<article class="flex items-center gap-x-4 rounded-xl bg-neutral-100 p-4 transition-colors hover:bg-neutral-95">
  <section class="bg-muted flex size-10 shrink-0 items-center justify-center rounded-lg">
    <Icon name="note" size={20} style="color:{entry.color ?? NOTE_DEFAULT_COLOR}" />
  </section>

  <section class="min-w-0 flex-1">
    <div class="flex items-center gap-x-2">
      <span class="text-foreground truncate text-sm font-medium">{entry.title}</span>
      {#if category}
        <span class="shrink-0 text-xs text-neutral-30">
          {categoryLabel(category)}
        </span>
      {/if}
    </div>
  </section>

  <section class="flex items-center gap-x-1">
    {#each actions as { icon, title, action }, i (title + i)}
      <CardAction style={title === 'Delete' ? 'danger' : 'default'} {icon} {title} {action} />
    {/each}
  </section>
</article>

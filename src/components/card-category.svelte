<script lang="ts">
  import CardAction from '#/components/card-action.svelte'
  import { CATEGORY_DEFAULT_COLOR } from '#lib/consts.ts'
  import type { CardProps } from '#/components/types.ts'
  import type { EntryCategoryProps } from '#lib/types.ts'

  const actions = [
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

  let { entry, onupdate, ondelete }: CardProps<EntryCategoryProps> = $props()
</script>

<article class="flex items-center gap-x-4 rounded-xl bg-neutral-100 p-4 transition-colors hover:bg-neutral-95">
  <section
    class="flex size-12 items-center justify-center rounded-xl text-xl"
    style="background-color: {entry.color || CATEGORY_DEFAULT_COLOR}40"
  >
    {entry.icon ?? ''}
  </section>

  <section class="min-w-0 flex-1">
    <span class="truncate text-sm font-medium text-neutral-30">
      {entry.name}
    </span>
  </section>

  <section class="flex items-center gap-x-1">
    {#each actions as { icon, title, action }, i (title + i)}
      <CardAction style={title === 'Delete' ? 'danger' : 'default'} {icon} {title} {action} />
    {/each}
  </section>
</article>

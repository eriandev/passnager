<script lang="ts">
  import { charToHex } from '#lib/utils/color.ts'
  import CardAction from '#/components/card-action.svelte'
  import type { CardSecretProps } from '#/components/types.ts'

  const { entry, onupdate, ondelete, oncopysecret, oncopyusername }: CardSecretProps = $props()
  const initial = $derived(getInitial(entry.url))
  const avatarHexColor = $derived(charToHex(initial))
  const actions = [
    {
      icon: 'person',
      title: 'Copy username',
      action: () => oncopyusername(entry.username),
    },
    {
      icon: 'copy',
      style: 'shiny',
      title: 'Copy password',
      action: () => oncopysecret(entry.id),
    },
    {
      icon: 'edit',
      title: 'Update',
      action: () => onupdate(entry),
    },
    {
      icon: 'trash',
      title: 'Delete',
      style: 'danger',
      action: () => ondelete(entry.id),
    },
  ] as const

  function getDomain(url: string) {
    try {
      return new URL(url).hostname
    } catch {
      return url
    }
  }

  function getInitial(url: string) {
    const domain = getDomain(url)
    const letter = domain.replace(/^(https?:\/\/)?www\./, '').charAt(0)
    return (letter || '?').toUpperCase()
  }
</script>

<article class="flex items-center gap-x-4 rounded-xl bg-neutral-100 p-4 transition-colors hover:bg-neutral-95">
  <span
    class="text-md flex size-10 items-center justify-center rounded-xl leading-none font-bold uppercase select-none"
    style="color: {avatarHexColor}; background-color: {avatarHexColor}22"
  >
    {initial}
  </span>

  <section class="grid min-w-0 flex-1 truncate">
    <span class="font-semibold text-neutral-10">
      {getDomain(entry.url)}
    </span>
    <span class="text-sm text-neutral-30">
      {entry.username}
    </span>
  </section>

  <section class="hidden items-center text-neutral-10 lg:flex">
    <span class="font-mono text-xs tracking-[0.25em]">••••••••••••••••••••</span>
  </section>

  <section class="flex items-center gap-x-1">
    {#each actions as action, i (action.title + i)}
      <CardAction {...action} />
    {/each}
  </section>
</article>

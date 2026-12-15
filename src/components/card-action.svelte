<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import type { CardAction } from '#/components/types.ts'

  const { title, icon, style = 'default', action }: CardAction = $props()
  const styles = {
    shiny: 'hover:bg-neutral-90 hover:text-primary',
    default: 'hover:bg-neutral-90 hover:text-neutral-10',
    danger: 'hover:bg-destructive-60/40 hover:text-neutral-10',
  } as const
</script>

<button {title} class={['cursor-pointer rounded-lg p-2 text-neutral-30', styles[style]]} onclick={action}>
  <Icon name={icon} size={16} />
</button>

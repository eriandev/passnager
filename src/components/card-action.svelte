<script lang="ts">
  import Icon from '@/components/icon.svelte'
  import type { CardAction } from '@/components/types'

  let { title, danger, icon, action }: CardAction = $props()
</script>

<button
  {title}
  type="button"
  class={[
    'text-muted-foreground rounded-lg p-2',
    danger ? 'hover:bg-destructive/15 hover:text-destructive' : 'hover:bg-muted hover:text-foreground',
  ]}
  onclick={action}
>
  <Icon name={icon} size={16} />
</button>

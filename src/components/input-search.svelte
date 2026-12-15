<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import Input from '#/components/input.svelte'
  import type { SearchInputProps } from '#/components/types.ts'

  let { value = $bindable(), class: extraClass, ...restProps }: SearchInputProps = $props()
</script>

<Input bind:value {...restProps} type="search" class={['pl-1', extraClass]}>
  {#snippet leftSlot()}
    <div class="pl-4">
      <Icon name="search" size={20} class="text-neutral-50" />
    </div>
  {/snippet}
</Input>

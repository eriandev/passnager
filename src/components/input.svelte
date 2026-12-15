<script lang="ts">
  import type { InputProps } from '#/components/types.ts'

  let {
    id,
    leftSlot,
    rightSlot,
    containerClass,
    class: extraClass,
    value = $bindable(),
    ...restProps
  }: InputProps = $props()
</script>

<label class={['flex w-full items-center gap-x-1.5 rounded-xl bg-neutral-95 py-0.5', containerClass]}>
  {@render leftSlot?.()}
  <input
    {id}
    bind:value
    class={['inline-flex h-11 w-full px-2.5 text-sm text-neutral-20 placeholder:text-neutral-40', extraClass]}
    {...restProps}
  />
  {@render rightSlot?.()}
</label>

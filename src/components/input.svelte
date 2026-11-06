<script lang="ts">
  import type { InputProps } from '@/components/types'

  let { id, leftSlot, rightSlot, class: extraClass, value = $bindable(), ...restProps }: InputProps = $props()
</script>

<label
  class={[
    'flex w-full items-center gap-x-1.5 rounded-xl border border-neutral-90 bg-neutral-110 py-0.5',
    {
      'pl-1': typeof leftSlot !== 'undefined',
      'pr-1': typeof rightSlot !== 'undefined',
    },
    extraClass,
  ]}
>
  {@render leftSlot?.()}
  <input
    {id}
    bind:value
    class="inline-flex min-h-11 w-full px-2.5 text-sm text-neutral-20 placeholder:text-neutral-40 hover:border-neutral-40"
    {...restProps}
  />
  {@render rightSlot?.()}
</label>

<script lang="ts">
  import { Select } from 'bits-ui'
  import Icon from '@/components/icon.svelte'
  import type { SelectProps } from '@/components/types'

  let { id, placeholder, items = [], value = null, icon, onValueChange }: SelectProps = $props()

  // Writable derived so the trigger label updates even when the parent only
  // listens to `onValueChange` and does not pass `value` back in. An update to
  // the `value` prop invalidates the local override and recomputes it.
  let selectedValue = $derived<string | null>(value)

  const selectedLabel = $derived(
    selectedValue ? (items.find((option) => option.value === selectedValue)?.label ?? placeholder) : placeholder,
  )

  // bits-ui's single select has exactly two states: a string, or nothing, and it
  // spells "nothing" differently depending on where you look — `''` in the value
  // it is given, `undefined` in the change it reports. Both mean the same thing to
  // the app, so the falsy check is on the value rather than an equality against
  // one spelling of it.
  function handleChange(v: string) {
    selectedValue = v ? v : null
    onValueChange(selectedValue)
  }
</script>

<Select.Root value={selectedValue ?? ''} {items} type="single" onValueChange={handleChange}>
  <Select.Trigger
    {id}
    aria-label={id ?? placeholder}
    class="inline-flex h-12.5 w-full items-center rounded-xl border border-neutral-90 bg-neutral-110 px-2.75 text-sm transition-colors duration-150 placeholder:text-neutral-40"
  >
    {@render icon?.()}
    {selectedLabel}
    <Icon name="unfold-more" size={18} class="ml-auto text-neutral-30" />
  </Select.Trigger>

  <Select.Portal>
    <Select.Content
      {id}
      sideOffset={10}
      class="focus-override shadow-popover z-50 max-h-(--bits-select-content-available-height) w-(--bits-select-anchor-width) min-w-(--bits-select-anchor-width) rounded-xl border border-neutral-90 bg-neutral-110 outline-hidden select-none data-[side=bottom]:translate-y-1 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:-translate-x-1 data-[side=left]:slide-in-from-right-2 data-[side=right]:translate-x-1 data-[side=right]:slide-in-from-left-2 data-[side=top]:-translate-y-1 data-[side=top]:slide-in-from-bottom-2 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95"
    >
      <Select.ScrollUpButton class="flex w-full items-center justify-center py-1">
        <Icon name="double-arrow-up" size={12} />
      </Select.ScrollUpButton>
      <Select.Viewport class="p-1.5">
        {#each items as { label, value, disabled } (value)}
          <Select.Item
            {value}
            {label}
            {disabled}
            class="flex h-10 w-full items-center justify-between rounded-lg py-3 pr-1.5 pl-5 text-sm transition-all duration-75 outline-none select-none data-highlighted:bg-neutral-90"
          >
            {#snippet children({ selected })}
              {label}
              {#if selected}
                <Icon name="check" size={18} aria-label="check" />
              {/if}
            {/snippet}
          </Select.Item>
        {/each}
      </Select.Viewport>
      <Select.ScrollDownButton class="flex w-full items-center justify-center py-1">
        <Icon name="double-arrow-down" size={12} />
      </Select.ScrollDownButton>
    </Select.Content>
  </Select.Portal>
</Select.Root>

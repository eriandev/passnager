<script lang="ts">
  import { Toggle } from 'bits-ui'
  import Icon from '@/components/icon.svelte'
  import Input from '@/components/input.svelte'
  import type { PasswordInputProps } from '@/components/types'

  let { value = $bindable(), ...restProps }: PasswordInputProps = $props()
  let isUnlocked = $state(false)
  let type = $derived(isUnlocked ? 'text' : 'password')
</script>

<Input bind:value {...restProps} {type}>
  {#snippet rightSlot()}
    <Toggle.Root
      aria-label="toggle password visibility"
      class="flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-lg transition-all duration-150 hover:bg-neutral-100 active:scale-[0.98] active:bg-neutral-90 data-[state=off]:text-neutral-10 data-[state=on]:bg-neutral-100 data-[state=on]:text-neutral-10 active:data-[state=on]:bg-neutral-90"
      bind:pressed={isUnlocked}
    >
      {#if isUnlocked}
        <Icon name="lock-open" class="size-6" />
      {:else}
        <Icon name="lock" class="size-6 text-neutral-30" />
      {/if}
    </Toggle.Root>
  {/snippet}
</Input>

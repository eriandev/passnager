<script lang="ts">
  import { Toggle } from 'bits-ui'
  import Icon from '#/components/icon.svelte'
  import Input from '#/components/input.svelte'
  import type { SecretInputProps } from '#/components/types.ts'

  let { value = $bindable(), ...restProps }: SecretInputProps = $props()
  let isUnlocked = $state(false)
  const type = $derived(isUnlocked ? 'text' : 'password')
  const iconName = $derived(isUnlocked ? 'lock-open' : 'lock')
</script>

<Input bind:value {...restProps} {type}>
  {#snippet rightSlot()}
    <div class="pr-1">
      <Toggle.Root
        aria-label="toggle visibility of the secret"
        class="flex size-10 shrink-0 cursor-pointer items-center justify-center rounded-lg transition-all duration-150 hover:bg-neutral-100 active:scale-[0.98] active:bg-neutral-90 data-[state=off]:text-neutral-10 data-[state=on]:bg-neutral-100 data-[state=on]:text-neutral-10 active:data-[state=on]:bg-neutral-90"
        bind:pressed={isUnlocked}
      >
        <Icon name={iconName} size={24} class={{ 'text-neutral-30': !isUnlocked }} />
      </Toggle.Root>
    </div>
  {/snippet}
</Input>

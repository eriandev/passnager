<script lang="ts">
  import { AlertDialog } from 'bits-ui'
  import type { AlertProps } from '#/components/types.ts'

  let { open = $bindable(false), title, description, actions }: AlertProps = $props()
</script>

<AlertDialog.Root bind:open>
  <AlertDialog.Portal>
    <AlertDialog.Overlay
      class="fixed inset-0 z-50 bg-neutral-120/80 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:animate-in data-[state=open]:fade-in-0"
    />
    <AlertDialog.Content
      class="fixed top-1/2 left-1/2 z-50 grid w-full max-w-[calc(100%-2rem)] -translate-x-1/2 -translate-y-1/2 gap-4 rounded-xl border border-neutral-90 bg-neutral-110 p-7 outline-hidden data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:zoom-out-95 data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 sm:max-w-lg md:w-full"
    >
      <section class="flex flex-col gap-y-4 pb-6">
        <AlertDialog.Title class="text-lg font-semibold tracking-tight text-neutral-10">{title}</AlertDialog.Title>
        {#if description && description.length > 0}
          <AlertDialog.Description class="text-sm">
            {#each description as paragraph, i (paragraph + i)}
              <p>{paragraph}</p>
            {/each}
          </AlertDialog.Description>
        {/if}
      </section>
      <section class="flex w-full items-center justify-center gap-2">
        {#each actions as { label, variant = 'secondary', action, disabled = false }, i (label + i)}
          {#if action}
            <AlertDialog.Action type="button" class={['btn', variant]} {disabled} onclick={action}>
              {label}
            </AlertDialog.Action>
          {:else}
            <AlertDialog.Cancel type="button" class={['btn', variant]}>{label}</AlertDialog.Cancel>
          {/if}
        {/each}
      </section>
    </AlertDialog.Content>
  </AlertDialog.Portal>
</AlertDialog.Root>

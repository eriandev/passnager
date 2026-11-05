<script lang="ts">
  import pkg from '../../package.json'
  import Icon from '@/components/icon.svelte'
  import type { LogoProps } from '@/components/types'

  let { showName = false, showVersion = false }: LogoProps = $props()
</script>

<div class="flex items-center gap-x-3 text-neutral-10">
  <div class="flex size-10 items-center justify-center rounded-lg bg-linear-to-br from-primary to-secondary">
    <Icon name="lock" class="size-6" />
  </div>
  {#if showName}
    <div class="grid gap-y-0.5">
      <strong class="text-xl font-bold capitalize">{pkg.name}</strong>
      {#if showVersion}
        <span class="font-mono text-xs text-neutral-30">v{pkg.version} Zero-Knowledge</span>
      {/if}
    </div>
  {/if}
</div>

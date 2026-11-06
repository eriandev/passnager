<script lang="ts">
  import pkg from '../../package.json'
  import Icon from '@/components/icon.svelte'
  import type { LogoProps } from '@/components/types'

  let { size = 48, showName = false, showVersion = false, orientation = 'horizontal' }: LogoProps = $props()
</script>

<div class={['flex items-center gap-3', { 'flex-col': orientation === 'vertical' }]}>
  <Icon name="logo" {size} />
  {#if showName}
    <div class="grid gap-y-0.5">
      <strong class="text-2xl font-bold text-neutral-10 capitalize">{pkg.name}</strong>
      {#if showVersion}
        <span class="font-mono text-xs text-neutral-30">v{pkg.version} Zero-Knowledge</span>
      {/if}
    </div>
  {/if}
</div>

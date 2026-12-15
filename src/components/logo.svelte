<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import type { LogoProps } from '#/components/types.ts'

  let { name, version, fullTag = false, size = 48, orientation = 'horizontal' }: LogoProps = $props()
  const versionLabel = $derived(fullTag ? `v${version} Zero-Knowledge` : `v${version}`)
</script>

<div class={['flex items-center gap-3', { 'flex-col': orientation === 'vertical' }]}>
  <Icon name="logo" {size} />
  {#if name}
    <div class="grid gap-y-0.5">
      <strong class="text-2xl font-bold text-neutral-10 capitalize">{name}</strong>
      {#if version}
        <span class="font-mono text-xs text-neutral-30">{versionLabel}</span>
      {/if}
    </div>
  {/if}
</div>

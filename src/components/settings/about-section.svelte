<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import Badge from '#/components/badge.svelte'
  import type { AboutSectionProps } from '#/components/settings/types.ts'

  const { info }: AboutSectionProps = $props()

  const cryptoKdf = $derived(info.runtime?.crypto.kdf ?? 'Argon2id')
  const cryptoProvider = $derived(info.runtime?.crypto.provider ?? 'RustCrypto')
  const targetPointerWidth = $derived(info.target?.pointerWidth ? `(${info.target.pointerWidth}-bit)` : '')
</script>

<section class="grid w-full gap-y-6 rounded-xl bg-neutral-95 p-6">
  <div class="flex items-center justify-between">
    <div class="flex items-center gap-x-3">
      <div class="grid size-10 place-items-center rounded-lg bg-primary-30">
        <Icon name="verified" size={24} class="text-primary-80" />
      </div>
      <div class="grid">
        <div class="flex items-center gap-x-2">
          <strong class="text-xl text-neutral-20">Passnager Desktop</strong>
          <Badge label="v{info.version} {targetPointerWidth}" />
        </div>
        <span class="text-xs text-neutral-30">
          Tauri Native Client • {cryptoProvider}
          {cryptoKdf}
        </span>
      </div>
    </div>
    <div
      class="flex items-center gap-x-1.5 rounded-full bg-primary-80/50 px-3 py-1 text-xs leading-normal font-semibold text-primary-30"
    >
      <span class="block size-2 rounded-full bg-primary-30"></span>
      <span>Up to date</span>
    </div>
  </div>
</section>

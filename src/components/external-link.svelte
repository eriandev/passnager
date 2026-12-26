<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener'
  import type { ExternalLinkProps } from '#/components/types.ts'

  async function openExternalUrl(value: string) {
    try {
      const url = new URL(value)

      if (!['http:', 'https:'].includes(url.protocol)) {
        throw new Error('Unsupported URL protocol')
      }

      await openUrl(url.href)
    } catch (error) {
      console.error('Failed to open external URL:', error)
    }
  }

  const { to, children, ...restProps }: ExternalLinkProps = $props()
</script>

<a
  // eslint-disable-next-line svelte/no-navigation-without-resolve
  href={to}
  {...restProps}
  target="_blank"
  rel="noopener noreferrer"
  onclick={(event) => {
    event.preventDefault()
    void openExternalUrl(to)
  }}
>
  {@render children?.()}
</a>

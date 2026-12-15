<script lang="ts">
  import { InlineSvg } from '@usesvelte/inline-svg'
  import type { IconProps } from '#/components/types.ts'

  const { name, size, width, height, ...restProps }: IconProps = $props()
</script>

<InlineSvg {name} width={width ?? size} height={height ?? size} {...restProps} />

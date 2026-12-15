<script lang="ts">
  import type { BadgeProps } from '#/components/types.ts'

  const { label, shape = 'square', variant = 'default' }: BadgeProps = $props()

  const badgeStyles = {
    default: 'px-1 text-[0.625rem] bg-neutral-80/60 text-neutral-30',
    primary: 'px-2 font-semibold text-xs bg-primary-80/60 text-primary-30',
    secondary: 'px-1 text-[0.625rem] bg-secondary-80/60 text-secondary-30',
  } as const
</script>

<span
  class={[
    'grid h-5 place-items-center rounded font-mono leading-normal tracking-wide',
    {
      rounded: shape === 'square',
      'rounded-full': shape === 'round',
    },
    badgeStyles[variant],
  ]}
>
  {label}
</span>

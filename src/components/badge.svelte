<script lang="ts">
  import type { BadgeProps } from '@/components/types'

  const { label, variant = 'default' }: BadgeProps = $props()

  const badgeStyles = {
    default: 'px-1 py-0.5 text-[0.625rem] bg-neutral-80/60 text-neutral-30',
    primary: 'px-2 py-px font-semibold text-xs bg-primary-80/60 text-primary-30',
    secondary: 'px-1 py-0.5 text-[0.625rem] bg-secondary-80/60 text-secondary-30',
  } as const
</script>

<span class={['rounded font-mono leading-normal tracking-wide', badgeStyles[variant]]}>{label}</span>

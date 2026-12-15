<script lang="ts">
  import type { TextareaProps } from '#/components/types.ts'

  let { value = $bindable(), class: extraClass, ...restProps }: TextareaProps = $props()
</script>

<textarea
  bind:value
  class={[
    'w-full resize-none rounded-xl border border-neutral-90 bg-neutral-110 p-2.5 text-sm placeholder:text-neutral-40',
    extraClass,
  ]}
  {...restProps}></textarea>

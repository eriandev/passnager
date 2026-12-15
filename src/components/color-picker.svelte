<script lang="ts">
  import type { ColorPickerProps } from '#/components/types.ts'

  let { id, value = $bindable() }: ColorPickerProps = $props()
</script>

<input {id} bind:value type="color" class="h-12 w-24 shrink-0 cursor-pointer rounded-xl p-0.5" />

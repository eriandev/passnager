<script lang="ts">
  import { useAuth } from '$lib/auth.svelte'
  import { useAppInfo } from '$lib/app-info.svelte'
  import Toaster from '@/components/toaster.svelte'
  import '@/app.css'

  useAppInfo().load()
  const auth = useAuth()

  let { children } = $props()

  $effect(() => {
    auth.checkConfigured()
  })
</script>

<Toaster />
{@render children()}

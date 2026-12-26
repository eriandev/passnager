<script lang="ts">
  import { useAuth } from '#lib/auth.svelte.ts'
  import { useAppInfo } from '#lib/app-info.svelte.ts'
  import AboutSection from '#/components/settings/about-section.svelte'
  import AccountSection from '#/components/settings/account-section.svelte'

  const auth = useAuth()
  const info = useAppInfo()
</script>

<div class="mx-auto grid max-w-4xl gap-y-8">
  <h1 class="text-4xl font-bold text-neutral-10">Settings</h1>

  <div class="grid gap-y-6">
    <AccountSection {auth} {info} />
    <AboutSection {info} />
  </div>
</div>

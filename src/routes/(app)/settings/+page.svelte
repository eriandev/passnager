<script lang="ts">
  import AboutSection from '#/components/settings/about-section.svelte'
  import AccountSection from '#/components/settings/account-section.svelte'
</script>

<div class="mx-auto grid max-w-4xl gap-y-8">
  <h1 class="text-4xl font-bold text-neutral-10">Settings</h1>

  <div class="grid gap-y-6">
    <AccountSection />
    <AboutSection />
  </div>
</div>

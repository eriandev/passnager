<script lang="ts">
  import Icon from '#/components/icon.svelte'
  import Logo from '#/components/logo.svelte'
  import type { SidebarProps } from '#/components/types.ts'

  type NavPath = (typeof navItems)[number]['path']

  const settingsPath = '/settings'
  const navItems = [
    { path: '/passwords', label: 'Passwords', icon: 'key' },
    { path: '/notes', label: 'Notes', icon: 'note' },
    { path: '/categories', label: 'Categories', icon: 'folder' },
  ] as const

  let { name, version, currentPath = '/', onlock, onnavigate }: SidebarProps = $props()

  function handleNavigate(path: NavPath) {
    onnavigate(path)
  }

  function handleSettingsNavigation() {
    onnavigate(settingsPath)
  }

  function handleLock() {
    onlock()
  }
</script>

<aside class="flex h-full w-64 flex-col border-r border-neutral-100 bg-neutral-120">
  <header class="px-5 py-4">
    <Logo fullTag {name} {version} />
  </header>

  <nav class="flex flex-1 flex-col gap-y-1 px-3 py-4">
    {#each navItems as item (item.path)}
      <button
        onclick={() => handleNavigate(item.path)}
        class={[
          'group flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-neutral-30 transition-colors duration-150',
          { 'bg-primary-90 text-primary-30': currentPath === item.path },
          { 'hover:bg-primary-90 hover:text-neutral-10': currentPath !== item.path },
        ]}
      >
        <span
          class={[
            'flex size-5 shrink-0 items-center justify-center transition-transform group-hover:scale-110',
            { 'scale-110': currentPath === item.path },
          ]}
        >
          <Icon name={item.icon} size={20} />
        </span>
        {item.label}
      </button>
    {/each}
  </nav>

  <footer class="p-3">
    <div class="flex flex-col gap-y-1 border-t border-neutral-100 pt-2">
      <button
        class={[
          'group flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-neutral-30 transition-colors duration-150',
          { 'bg-primary-90 text-primary-30': currentPath === settingsPath },
          { 'hover:bg-primary-90 hover:text-neutral-10': currentPath !== settingsPath },
        ]}
        onclick={handleSettingsNavigation}
      >
        <span
          class={[
            'flex shrink-0 items-center justify-center transition-transform group-hover:scale-110',
            { 'scale-110': currentPath === settingsPath },
          ]}
        >
          <Icon name="settings" size={20} />
        </span>
        Settings
      </button>

      <button
        class="group flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-colors hover:bg-destructive-100/85 hover:text-destructive-20"
        onclick={handleLock}
      >
        <Icon name="lock-open" class="size-5 group-hover:hidden" />
        <span class="hidden scale-110 group-hover:block">
          <Icon name="lock" size={20} />
        </span>
        Lock Vault
      </button>
    </div>
  </footer>
</aside>

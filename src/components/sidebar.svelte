<script lang="ts">
  import Icon from '@/components/icon.svelte'
  import type { SidebarProps } from '@/components/types'

  type NavPath = (typeof navItems)[number]['path']

  const settingsPath = '/settings'
  const navItems = [
    { path: '/passwords', label: 'Passwords', icon: 'key' },
    { path: '/notes', label: 'Notes', icon: 'note' },
    { path: '/categories', label: 'Categories', icon: 'folder' },
  ] as const

  let { currentPath = '/', onlock, onnavigate }: SidebarProps = $props()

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

<aside class="flex h-full w-60 flex-col border-r border-dark-10">
  <header class="flex items-center gap-3 border-b border-dark-10 px-5 py-4">
    <div class="flex size-8 items-center justify-center rounded-lg bg-linear-to-br from-primary to-secondary">
      <Icon name="lock" class="size-4" />
    </div>
    <span class="text-lg font-bold text-white">Passnager</span>
  </header>

  <nav class="flex-1 flex flex-col gap-y-1 px-3 py-4">
    {#each navItems as item (item.path)}
      <button
        onclick={() => handleNavigate(item.path)}
        class={[
          'flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-colors',
          { 'bg-primary/20 text-primary': currentPath === item.path },
          { 'text-foreground hover:bg-primary/20': currentPath !== item.path },
        ]}
      >
        <Icon name={item.icon} class="size-5" />
        {item.label}
      </button>
    {/each}
  </nav>

  <footer class="flex flex-col gap-y-1 border-t border-dark-10 p-3">
    <button
      class={[
        'flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-colors',
        { 'bg-primary/20 text-primary': currentPath === settingsPath },
        { 'text-foreground hover:bg-primary/20': currentPath !== settingsPath },
      ]}
      onclick={handleSettingsNavigation}
    >
      <Icon name="settings" class="size-5" />
      Settings
    </button>

    <button
      class="group flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium text-foreground transition-colors hover:bg-destructive/20 hover:text-destructive"
      onclick={handleLock}
    >
      <Icon name="lock-open" class="size-5 group-hover:hidden" />
      <Icon name="lock" class="size-5 hidden group-hover:block" />
      Lock
    </button>
  </footer>
</aside>

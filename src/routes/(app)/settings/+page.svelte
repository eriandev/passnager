<script lang="ts">
  import CaretRight from 'phosphor-svelte/lib/CaretRightIcon'
  import { useAuth } from '$lib/auth.svelte'
  import { useNavigation } from '@/lib/navigation.svelte'
  import ModalAboutApp from '@/components/modal-show-about.svelte'
  import ModalUpdateMaster from '@/components/modal-update-master.svelte'
  import { SettingsModalId, type SettingsAction, type SettingsSection } from '@/lib/types'

  const auth = useAuth()
  const navigation = useNavigation()

  let showAboutApp = $state(false)
  let showUpdateMaster = $state(false)

  const sections: SettingsSection[] = [
    {
      items: [
        {
          title: 'About the app',
          action: { type: 'modal', id: SettingsModalId.SHOW_ABOUT },
        },
        {
          title: 'Change master password',
          action: { type: 'modal', id: SettingsModalId.UPDATE_MASTER },
        },
      ],
    },
  ]

  function handleAction(action: SettingsAction) {
    if (action.type === 'route') navigation.goto(action.to)
    else if (action.id === SettingsModalId.SHOW_ABOUT) showAboutApp = true
    else if (action.id === SettingsModalId.UPDATE_MASTER) showUpdateMaster = true
  }
</script>

<div class="grid gap-y-8 mx-auto max-w-4xl">
  <h1 class="text-3xl font-bold text-foreground">Settings</h1>

  <section class="grid gap-y-8">
    {#each sections as section (section.title)}
      <article class="grid gap-y-4">
        {#if section.title}
          <h2 class="text-2xl font-bold text-foreground capitalize">{section.title}</h2>
        {/if}

        <div class="w-full grid rounded-xl border border-border-card">
          {#each section.items as { title, action }, i (title + i)}
            {@const firstItem = i === 0}
            {@const lastItem = i === section.items.length - 1}

            <button
              class={[
                'flex items-center justify-between bg-background-alt p-4 cursor-pointer hover:bg-muted',
                {
                  'rounded-b-xl': lastItem,
                  'rounded-t-xl': firstItem,
                  'border-b border-border-card': !lastItem,
                },
              ]}
              onclick={() => handleAction(action)}
            >
              <h3>{title}</h3>

              {#if action.type === 'route'}
                <CaretRight size="16" weight="bold" />
              {/if}
            </button>
          {/each}
        </div>
      </article>
    {/each}
  </section>
</div>

<ModalAboutApp bind:open={showAboutApp} />
<ModalUpdateMaster bind:open={showUpdateMaster} onchange={auth.changePassword} />

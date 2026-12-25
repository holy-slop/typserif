<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { teamIcon } from '#lib/ts/account/team-icons';
    import { activeTeamStore, teamsStore } from '#lib/ts/account/workspace';

    let { disabled }: { disabled: boolean } = $props();

    let activeId = $derived($activeTeamStore?.id ?? null);
</script>

{#snippet option(label: string, icon: string, color: string | null, active: boolean, onselect: () => void)}
    <button
        onclick={onselect}
        {disabled}
        aria-pressed={active}
        title={label}
        class="flex items-center gap-1.5 border px-2.5 py-1 text-xs font-medium transition-colors disabled:opacity-50 {active
            ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
            : 'border-[var(--color-line)] bg-[var(--color-surface)] text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
    >
        <Icon {icon} class="flex-shrink-0 text-sm" style={color ? `color: ${color};` : ''} />
        <span class="max-w-40 truncate">{label}</span>
    </button>
{/snippet}

{#if $teamsStore.length > 0}
    <div class="mb-4 flex flex-wrap gap-1.5" role="group" aria-label="Whose trash to show">
        {@render option('Home', 'mdi:home-outline', null, activeId === null, () => activeTeamStore.set(null))}
        {#each $teamsStore as team (team.id)}
            {@render option(team.name, teamIcon(team.icon), team.color ?? null, activeId === team.id, () => activeTeamStore.set(team))}
        {/each}
    </div>
{/if}

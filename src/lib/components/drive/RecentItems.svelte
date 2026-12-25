<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import DriveEmptyState from './DriveEmptyState.svelte';
    import { fetchRecent, openedAgo, recentIcon, recentUrl, type RecentItem } from '#lib/ts/drive/recent';
    import { matchesItem, type DriveSearch } from '#lib/ts/drive/search';
    import { starredStore } from '#lib/ts/drive/stars';
    import { tagsByItem } from '#lib/ts/drive/tags';

    let { search }: { search: DriveSearch } = $props();

    let items = $state<RecentItem[]>([]);
    let loading = $state(true);
    let visibleItems = $derived(items.filter((item) => matchesItem(search, item, item.kind, $starredStore, $tagsByItem)));

    onMount(async () => {
        items = await fetchRecent();
        loading = false;
    });
</script>

{#if loading}
    <div class="min-h-[45vh] flex items-center justify-center text-[var(--color-ink-muted)]">
        <Icon icon="mdi:loading" class="text-3xl animate-spin" />
    </div>
{:else if items.length === 0}
    <DriveEmptyState icon="mdi:history" heading="Nothing opened yet" message="Documents, projects, drawings and files you open will appear here." />
{:else if visibleItems.length === 0}
    <DriveEmptyState icon="mdi:magnify-remove-outline" heading="No matches" message="Nothing you opened recently matches your search." />
{:else}
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
        {#each visibleItems as item (`${item.kind}:${item.id}`)}
            <a href={recentUrl(item)} class="flex items-center gap-3 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2.5 transition hover:border-[var(--color-accent)]">
                <span class="flex h-9 w-9 flex-shrink-0 items-center justify-center rounded-md bg-[var(--color-accent-soft)] text-[var(--color-accent)]">
                    <Icon icon={recentIcon(item)} class="text-xl" />
                </span>
                <span class="min-w-0">
                    <span class="block truncate text-sm font-medium text-[var(--color-ink)]">{item.name}</span>
                    <span class="block text-xs text-[var(--color-ink-muted)]">{openedAgo(item.opened_at)}</span>
                </span>
            </a>
        {/each}
    </div>
{/if}

<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass } from '#lib/ts/ui/settings';
    import { KEY_ITEM_ICONS, type KeyItemChoice } from '#lib/ts/account/api-keys';

    let { chosen = $bindable() }: { chosen: KeyItemChoice[] } = $props();

    const SEARCH_DELAY_MS = 200;

    let query = $state('');
    let found = $state<KeyItemChoice[]>([]);
    let error = $state('');
    let searchTimer: ReturnType<typeof setTimeout> | undefined;
    let latestSearch = 0;

    let available = $derived(found.filter((choice) => !chosen.some((item) => isSame(item, choice))));

    function isSame(first: KeyItemChoice, second: KeyItemChoice) {
        return first.kind === second.kind && first.id === second.id;
    }

    async function search() {
        const searchNumber = ++latestSearch;
        try {
            const response = await fetch(`/api/keys/items?q=${encodeURIComponent(query.trim())}`);
            if (!response.ok) throw new Error();
            const choices: KeyItemChoice[] = await response.json();
            if (searchNumber !== latestSearch) return;
            found = choices;
            error = '';
        } catch {
            if (searchNumber === latestSearch) error = 'Your items could not be loaded.';
        }
    }

    function searchSoon() {
        clearTimeout(searchTimer);
        searchTimer = setTimeout(search, SEARCH_DELAY_MS);
    }

    function add(choice: KeyItemChoice) {
        chosen = [...chosen, choice];
    }

    function remove(choice: KeyItemChoice) {
        chosen = chosen.filter((item) => !isSame(item, choice));
    }

    onMount(() => {
        search();
        return () => clearTimeout(searchTimer);
    });
</script>

<div class="mt-3 space-y-2">
    {#if chosen.length > 0}
        <ul class="flex flex-wrap gap-2" aria-label="Chosen items">
            {#each chosen as item (`${item.kind}:${item.id}`)}
                <li class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent-soft)] px-2 py-1 text-xs text-[var(--color-ink)]">
                    <Icon icon={KEY_ITEM_ICONS[item.kind]} class="text-sm" />
                    <span class="max-w-48 truncate">{item.title}</span>
                    <button type="button" onclick={() => remove(item)} aria-label={`Remove ${item.title}`} class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]">
                        <Icon icon="mdi:close" class="text-sm" />
                    </button>
                </li>
            {/each}
        </ul>
    {/if}
    <input type="search" bind:value={query} oninput={searchSoon} placeholder="Search documents, projects and folders" aria-label="Search items" class="{inputClass} sm:!max-w-none" />
    {#if error}
        <p class="text-xs text-[var(--color-danger)]">{error}</p>
    {:else if available.length > 0}
        <ul class="max-h-48 overflow-y-auto rounded-md border border-[var(--color-line)]">
            {#each available as choice (`${choice.kind}:${choice.id}`)}
                <li>
                    <button type="button" onclick={() => add(choice)} class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]">
                        <Icon icon={KEY_ITEM_ICONS[choice.kind]} class="flex-shrink-0 text-base text-[var(--color-ink-muted)]" />
                        <span class="truncate">{choice.title}</span>
                    </button>
                </li>
            {/each}
        </ul>
    {:else}
        <p class="text-xs text-[var(--color-ink-muted)]">No items to add.</p>
    {/if}
</div>

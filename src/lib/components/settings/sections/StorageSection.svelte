<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { formatBytes } from '#lib/ts/ui/settings';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import TrashCard from './TrashCard.svelte';
    import { storageCategories, type StorageStats } from '#lib/ts/account/storage-categories';


    let stats = $state<StorageStats | null>(null);
    let loadFailed = $state(false);

    let hasQuota = $derived(stats !== null && stats.quota_bytes > 0);
    let barScale = $derived(stats ? (hasQuota ? stats.quota_bytes : stats.total_size_bytes) : 0);

    function share(bytes: number) {
        return barScale > 0 ? Math.min(100, (bytes / barScale) * 100) : 0;
    }

    onMount(async () => {
        try {
            const res = await fetch('/api/auth/storage');
            if (res.ok) stats = await res.json();
            else loadFailed = true;
        } catch {
            loadFailed = true;
        }
    });
</script>

<SettingsHeader title="Storage" description="How much space your documents, files, projects, fonts and trash use." icon="mdi:harddisk" />

<SettingsCard padded>
    {#if loadFailed}
        <p class="text-sm text-[var(--color-danger)]">Could not load storage usage.</p>
    {:else if !stats}
        <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Calculating...</p>
    {:else}
        <div class="flex items-end justify-between gap-4">
            <div>
                <p class="text-xs font-medium uppercase tracking-wider text-[var(--color-ink-muted)]">Total used</p>
                <p class="mt-1 text-3xl font-semibold text-[var(--color-ink)] tabular-nums">{formatBytes(stats.total_size_bytes)}</p>
            </div>
            <p class="text-sm text-[var(--color-ink-muted)] tabular-nums">
                {hasQuota ? `of ${formatBytes(stats.quota_bytes)}` : 'No storage limit'}
            </p>
        </div>

        <div class="mt-5 flex h-2.5 w-full overflow-hidden rounded-sm bg-[var(--color-surface-sunken)]" role="img" aria-label="Storage breakdown">
            {#each storageCategories as category (category.label)}
                <div class="h-full {category.colorClass}" style="width: {share(category.bytes(stats))}%"></div>
            {/each}
        </div>

        <dl class="mt-5 grid grid-cols-1 gap-3 sm:grid-cols-3 lg:grid-cols-5">
            {#each storageCategories as category (category.label)}
                <div class="flex items-center gap-3 rounded-md border border-[var(--color-line)] p-3">
                    <span class="h-3 w-3 flex-shrink-0 rounded-full {category.colorClass}"></span>
                    <div class="min-w-0">
                        <dt class="text-xs text-[var(--color-ink-muted)]">{category.label}</dt>
                        <dd class="text-sm font-semibold text-[var(--color-ink)] tabular-nums">{formatBytes(category.bytes(stats))}</dd>
                    </div>
                </div>
            {/each}
        </dl>
    {/if}
</SettingsCard>

<div class="mt-6">
    <TrashCard />
</div>

<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { formatSize } from '#lib/ts/drive/filters';
    import { uploadQueue, type UploadItem } from '#lib/ts/drive/upload-queue.svelte';

    let doneCount = $derived(uploadQueue.items.filter((item) => item.status === 'done').length);
    let failedCount = $derived(uploadQueue.items.filter((item) => item.status === 'failed').length);
    let title = $derived.by(() => {
        const total = uploadQueue.items.length;
        if (!uploadQueue.finished) return `Uploading ${Math.min(doneCount + failedCount + 1, total)} of ${total}`;
        if (failedCount > 0) return `${doneCount} uploaded, ${failedCount} failed`;
        return `${doneCount} ${doneCount === 1 ? 'file' : 'files'} uploaded`;
    });

    const percent = (item: UploadItem) => Math.round(item.fraction * 100);

    function statusText(item: UploadItem) {
        if (item.status === 'waiting') return 'Waiting';
        if (item.status === 'saving') return 'Saving';
        if (item.status === 'done') return formatSize(item.sizeBytes);
        if (item.status === 'failed') return 'Failed';
        return `${percent(item)}%`;
    }
</script>

{#if uploadQueue.items.length > 0}
    <section
        aria-label="Uploads"
        class="fixed bottom-4 right-4 z-[150] w-80 max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] text-[var(--color-ink)] shadow-xl"
    >
        <header class="flex items-center justify-between gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface-muted)] px-3 py-2">
            <h2 class="text-sm font-semibold" aria-live="polite">{title}</h2>
            {#if uploadQueue.finished}
                <button onclick={() => uploadQueue.clear()} class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]" aria-label="Close uploads">
                    <Icon icon="mdi:close" class="text-base" />
                </button>
            {/if}
        </header>
        <ul class="max-h-64 overflow-y-auto">
            {#each uploadQueue.items as item (item.id)}
                <li class="px-3 py-2">
                    <div class="flex items-center gap-2 text-sm">
                        <span class="min-w-0 flex-1 truncate" title={item.name}>{item.name}</span>
                        <span class="shrink-0 text-xs tabular-nums {item.status === 'failed' ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">{statusText(item)}</span>
                        {#if item.status === 'done'}
                            <Icon icon="mdi:check-circle" class="shrink-0 text-base text-[var(--color-accent)]" />
                        {/if}
                    </div>
                    {#if item.status === 'failed'}
                        <p class="mt-1 break-words text-xs text-[var(--color-danger)]">{item.error}</p>
                    {:else}
                        <div
                            role="progressbar"
                            aria-label={item.name}
                            aria-valuemin="0"
                            aria-valuemax="100"
                            aria-valuenow={percent(item)}
                            class="mt-1.5 h-1 overflow-hidden rounded-full bg-[var(--color-surface-sunken)]"
                        >
                            <div
                                class="h-full rounded-full bg-[var(--color-accent)] transition-[width] duration-200 {item.status === 'saving' ? 'animate-pulse' : ''}"
                                style="width: {percent(item)}%"
                            ></div>
                        </div>
                    {/if}
                </li>
            {/each}
        </ul>
    </section>
{/if}

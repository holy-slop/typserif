<script lang="ts">
    import { itemKey, tagsByItem } from '#lib/ts/drive/tags';
    import type { DriveCategory } from '#lib/ts/drive/filters';

    let { kind, id, limit = Infinity }: { kind: DriveCategory; id: string; limit?: number } = $props();

    let tags = $derived($tagsByItem.get(itemKey(kind, id)) ?? []);

    let shown = $derived(tags.slice(0, limit));
    let hiddenCount = $derived(tags.length - shown.length);
    let allNames = $derived(tags.map((tag) => tag.name).join(', '));
</script>

{#if tags.length > 0}
    <span class="pointer-events-auto flex min-w-0 flex-wrap items-center gap-1 text-[11px] font-medium leading-none text-[var(--color-ink-muted)]" title={allNames}>
        {#each shown as tag (tag.id)}
            <span class="flex h-5 min-w-0 items-center gap-1.5 bg-[var(--color-surface-sunken)] px-1.5">
                <span class="h-2 w-2 shrink-0" style="background-color: {tag.color}"></span>
                <span class="max-w-32 truncate leading-5">{tag.name}</span>
            </span>
        {/each}
        {#if hiddenCount > 0}
            <span class="flex h-5 shrink-0 items-center bg-[var(--color-surface-sunken)] px-1.5">+{hiddenCount}</span>
        {/if}
    </span>
{/if}

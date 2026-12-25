<script lang="ts">
    import type { Snippet } from 'svelte';

    let { title, description, actions, children, footer, padded = false }: {
        title?: string;
        description?: string;
        actions?: Snippet;
        children: Snippet;
        footer?: Snippet;
        padded?: boolean;
    } = $props();
</script>

<section class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] overflow-hidden">
    {#if title}
        <div class="flex flex-wrap items-center justify-between gap-3 px-5 py-4 border-b border-[var(--color-line)]">
            <div class="min-w-0">
                <h2 class="text-sm font-semibold text-[var(--color-ink)]">{title}</h2>
                {#if description}
                    <p class="mt-0.5 text-xs text-[var(--color-ink-muted)]">{description}</p>
                {/if}
            </div>
            {#if actions}
                <div class="flex flex-wrap items-center gap-2">{@render actions()}</div>
            {/if}
        </div>
    {/if}
    <div class={padded ? 'p-5' : 'divide-y divide-[var(--color-line)]'}>
        {@render children()}
    </div>
    {#if footer}
        <div class="flex items-center justify-end gap-2 px-5 py-3 border-t border-[var(--color-line)] bg-[var(--color-surface-muted)]">
            {@render footer()}
        </div>
    {/if}
</section>

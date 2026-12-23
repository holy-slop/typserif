<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { TextFileSession } from '#lib/ts/drive/text-file-session.svelte';

    let { session }: { session: TextFileSession } = $props();

    const buttonClass = 'rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2.5 py-1 text-xs font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]';
</script>

<div role="alert" class="flex flex-wrap items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface-muted)] px-4 py-2 text-sm text-[var(--color-ink)]">
    <Icon icon="mdi:alert-circle-outline" class="shrink-0 text-lg text-[var(--color-danger)]" />
    <span class="min-w-0 flex-1">This file was changed somewhere else, so your changes were not saved.</span>
    <button type="button" class={buttonClass} onclick={() => session.keepOwnVersion()}>Keep my version</button>
    <button type="button" class={buttonClass} onclick={() => session.loadOtherVersion()}>Load the other version</button>
</div>

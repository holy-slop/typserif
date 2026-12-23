<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { TextFileSession } from '#lib/ts/drive/text-file-session.svelte';

    let { session }: { session: TextFileSession } = $props();

    const labels = {
        saved: { icon: 'mdi:check', text: 'Saved' },
        unsaved: { icon: 'mdi:circle-medium', text: 'Not saved yet' },
        saving: { icon: 'mdi:loading', text: 'Saving' },
        failed: { icon: 'mdi:alert-circle-outline', text: 'Could not save' },
        conflict: { icon: 'mdi:alert-circle-outline', text: 'Not saved' }
    };

    let label = $derived(labels[session.saveState]);
    let isProblem = $derived(session.saveState === 'failed' || session.saveState === 'conflict');
</script>

<span role="status" title={session.problem || undefined} class="flex shrink-0 items-center gap-1 text-xs {isProblem ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
    <Icon icon={label.icon} class="text-sm {session.saveState === 'saving' ? 'animate-spin' : ''}" />
    {label.text}
</span>
{#if session.saveState === 'failed'}
    <button type="button" onclick={() => session.save()} class="shrink-0 text-xs font-medium text-[var(--color-accent)] hover:underline">Try again</button>
{/if}

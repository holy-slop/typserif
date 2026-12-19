<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { FolderRights } from '#lib/ts/sharing/folder-rights';

    let {
        rights,
        editable,
        busy = false,
        onchange
    }: {
        rights: FolderRights;
        editable: boolean;
        busy?: boolean;
        onchange?: (rights: FolderRights) => void;
    } = $props();

    const options = [
        { key: 'can_create', label: 'Add files', icon: 'mdi:file-plus-outline', hint: 'Can add documents, drawings, projects, files and folders' },
        { key: 'can_delete', label: 'Delete files', icon: 'mdi:delete-outline', hint: 'Can move items in this folder to your trash' }
    ] as const;
</script>

<div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Folder rights">
    {#each options as option (option.key)}
        {@const active = rights[option.key]}
        {#if editable}
            <button
                type="button"
                aria-pressed={active}
                title={option.hint}
                disabled={busy}
                onclick={() => onchange?.({ ...rights, [option.key]: !active })}
                class="inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-xs font-medium transition disabled:opacity-50 {active
                    ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-accent)]'
                    : 'border-[var(--color-line)] text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
            >
                <Icon icon={active ? 'mdi:check' : option.icon} class="text-sm" />
                {option.label}
            </button>
        {:else if active}
            <span title={option.hint} class="inline-flex items-center gap-1 rounded-md bg-[var(--color-surface-sunken)] px-2 py-0.5 text-xs font-medium text-[var(--color-ink-muted)]">
                <Icon icon={option.icon} class="text-sm" />
                {option.label}
            </span>
        {/if}
    {/each}
</div>

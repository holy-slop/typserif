<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import HeaderIconButton from '#lib/components/editor/header/HeaderIconButton.svelte';
    import NotificationsBell from '#lib/components/notifications/NotificationsBell.svelte';
    import { choosePreviewMode, previewModeOptions, previewModeStore } from '#lib/ts/preview/mode';
    import { outlineVisibleStore } from '#lib/ts/store';
    import type { TextFileSession } from '#lib/ts/drive/text-file-session.svelte';
    import SaveStateLabel from './SaveStateLabel.svelte';

    let { session, name, driveHref, isMarkdown, canEdit, canRename, onRename, onDownload }: {
        session: TextFileSession;
        name: string;
        driveHref: string;
        isMarkdown: boolean;
        canEdit: boolean;
        canRename: boolean;
        onRename: () => void;
        onDownload: () => void;
    } = $props();
</script>

<header class="flex items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2">
    <a href={driveHref} title="Back to the drive" aria-label="Back to the drive" class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
        <Icon icon="mdi:arrow-left" class="text-lg" />
    </a>
    <Icon icon={isMarkdown ? 'mdi:language-markdown-outline' : 'mdi:file-document-outline'} class="shrink-0 text-xl text-[var(--color-accent)]" />
    {#if canRename}
        <button type="button" onclick={onRename} title="Rename" class="min-w-0 truncate rounded px-1 font-semibold hover:bg-[var(--color-surface-sunken)]">{name}</button>
    {:else}
        <h1 class="min-w-0 truncate px-1 font-semibold">{name}</h1>
    {/if}
    {#if canEdit}
        <SaveStateLabel {session} />
    {:else}
        <span class="shrink-0 text-xs text-[var(--color-ink-muted)]">View only</span>
    {/if}
    <div class="flex-1"></div>
    <NotificationsBell />
    {#if canEdit && isMarkdown}
        <HeaderIconButton icon="mdi:format-list-bulleted" label="Outline" active={$outlineVisibleStore} onclick={() => ($outlineVisibleStore = !$outlineVisibleStore)} />
        {#each previewModeOptions as option (option.value)}
            <HeaderIconButton icon={option.icon} label={option.label} active={$previewModeStore === option.value} onclick={() => choosePreviewMode(option.value)} />
        {/each}
    {/if}
    <HeaderIconButton icon="mdi:download" label="Download" onclick={onDownload} />
</header>

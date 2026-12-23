<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import type { Snippet } from 'svelte';
    import type { NewItem } from '#lib/ts/drive/create-items';
    import NewItemMenu from './NewItemMenu.svelte';

    type FolderCrumb = { id: string; name: string };

    let {
        title,
        folderPath,
        showActions,
        showPath = false,
        rootLabel = 'Home',
        rootIcon = 'mdi:home-outline',
        createItems,
        importItems,
        dragOverBreadcrumbIndex,
        onNavigate,
        onDropOnCrumb,
        onDragOverCrumb,
        onUpload,
        controls = undefined
    }: {
        title: string;
        folderPath: FolderCrumb[];
        showActions: boolean;
        showPath?: boolean;
        rootLabel?: string;
        rootIcon?: string;
        createItems: NewItem[];
        importItems: NewItem[];
        dragOverBreadcrumbIndex: number | null;
        onNavigate: (index: number) => void;
        onDropOnCrumb: (e: DragEvent, folderId: string | null) => void;
        onDragOverCrumb: (index: number | null) => void;
        onUpload: () => void;
        controls?: Snippet;
    } = $props();

    let showNewMenu = $state(false);

    function handleWindowClick(e: MouseEvent) {
        if (!(e.target as HTMLElement).closest('.new-menu-container')) {
            showNewMenu = false;
        }
    }
</script>

<svelte:window onclick={handleWindowClick} />

<header class="mb-6">
    {#if (showActions || showPath) && folderPath.length > 0}
        <nav class="flex items-center gap-1 text-xs text-[var(--color-ink-muted)] mb-2 flex-wrap" aria-label="Folder path">
            <button
                onclick={() => onNavigate(-1)}
                ondragover={(e) => { e.preventDefault(); onDragOverCrumb(-1); }}
                ondragleave={() => onDragOverCrumb(null)}
                ondrop={(e) => onDropOnCrumb(e, null)}
                class="flex items-center gap-1 px-1.5 py-0.5 rounded hover:text-[var(--color-ink)] transition-colors {dragOverBreadcrumbIndex === -1 ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
            >
                <Icon icon={rootIcon} class="text-sm" />
                {rootLabel}
            </button>
            {#each folderPath as folder, index}
                <span class="opacity-50">/</span>
                <button
                    onclick={() => onNavigate(index)}
                    ondragover={(e) => { e.preventDefault(); onDragOverCrumb(index); }}
                    ondragleave={() => onDragOverCrumb(null)}
                    ondrop={(e) => onDropOnCrumb(e, folder.id)}
                    class="px-1.5 py-0.5 rounded truncate max-w-48 hover:text-[var(--color-ink)] transition-colors {dragOverBreadcrumbIndex === index ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
                >
                    {folder.name}
                </button>
            {/each}
        </nav>
    {/if}

    <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
        <h1 class="min-w-0 text-2xl font-bold text-[var(--color-ink)] truncate">{title}</h1>

        <div class="flex items-center gap-2 flex-wrap min-h-9.5">
            {#if controls}
                {@render controls()}
            {/if}

            {#if controls && showActions}
                <div class="w-px h-6 bg-[var(--color-line)] mx-1"></div>
            {/if}

            {#if showActions}
                <button onclick={onUpload} class="flex items-center gap-1.5 px-3 py-2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] text-sm font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] transition-colors">
                    <Icon icon="mdi:tray-arrow-up" class="text-lg" />
                    Upload
                </button>

                <div class="relative new-menu-container">
                    <button
                        onclick={() => (showNewMenu = !showNewMenu)}
                        aria-haspopup="menu"
                        aria-expanded={showNewMenu}
                        class="flex items-center gap-1.5 pl-3 pr-2.5 py-2 rounded-lg bg-[var(--color-accent)] text-sm font-semibold text-white hover:opacity-90 transition"
                    >
                        <Icon icon="mdi:plus" class="text-lg" />
                        New
                        <Icon icon="mdi:chevron-down" class="text-base opacity-80 transition-transform {showNewMenu ? 'rotate-180' : ''}" />
                    </button>

                    {#if showNewMenu}
                        <NewItemMenu {createItems} {importItems} onClose={() => (showNewMenu = false)} />
                    {/if}
                </div>
            {/if}
        </div>
    </div>
</header>

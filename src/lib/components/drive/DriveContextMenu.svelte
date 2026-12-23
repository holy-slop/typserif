<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { onMount, tick } from 'svelte';
    import type { DriveMenu, MenuAction } from '#lib/ts/drive/context-menu';
    import { placeSubmenu } from '#lib/ts/ui/menu-position';
    import FolderColorPicker from './FolderColorPicker.svelte';

    let { menu, onFolderColor = undefined, onClose }: {
        menu: DriveMenu;
        onFolderColor?: (folder: any, color: string | null) => void;
        onClose: () => void;
    } = $props();

    const SCREEN_MARGIN = 8;

    let menuElement: HTMLDivElement;
    let openGroup = $state<number | null>(null);
    let left = $state(0);
    let top = $state(0);

    onMount(() => {
        const bounds = menuElement.getBoundingClientRect();
        left = Math.max(SCREEN_MARGIN, Math.min(menu.x, window.innerWidth - bounds.width - SCREEN_MARGIN));
        top = Math.max(SCREEN_MARGIN, Math.min(menu.y, window.innerHeight - bounds.height - SCREEN_MARGIN));
        menuElement.focus({ preventScroll: true });
    });

    function run(action: MenuAction) {
        onClose();
        action.run();
    }

    function chooseColor(color: string | null) {
        const folder = menu.folder;
        onClose();
        onFolderColor?.(folder, color);
    }

    function closeWhenOutside(event: Event) {
        if (!menuElement.contains(event.target as Node)) onClose();
    }

    function itemsIn(menu: Element) {
        return [...menu.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')].filter((item) => item.closest('[role="menu"]') === menu);
    }

    async function openSubmenu(row: HTMLElement) {
        openGroup = Number(row.dataset.group);
        await tick();
        row.parentElement?.querySelector<HTMLButtonElement>('[role="menu"] [role="menuitem"]')?.focus();
    }

    function closeSubmenu() {
        const row = menuElement.querySelector<HTMLButtonElement>(`[data-group="${openGroup}"]`);
        openGroup = null;
        row?.focus();
    }

    function moveFocus(event: KeyboardEvent) {
        if (!['ArrowDown', 'ArrowUp', 'ArrowLeft', 'ArrowRight'].includes(event.key)) return;
        event.preventDefault();
        const focused = document.activeElement as HTMLElement;
        const menu = focused.closest('[role="menu"]') ?? menuElement;
        if (event.key === 'ArrowRight') {
            if (focused.dataset.group) openSubmenu(focused);
            return;
        }
        if (event.key === 'ArrowLeft') {
            if (menu !== menuElement) closeSubmenu();
            return;
        }
        const items = itemsIn(menu);
        const current = items.indexOf(focused as HTMLButtonElement);
        const next = event.key === 'ArrowDown' ? current + 1 : current < 0 ? items.length - 1 : current - 1 + items.length;
        items[next % items.length]?.focus();
    }
</script>

<svelte:window
    onpointerdown={closeWhenOutside}
    onwheel={closeWhenOutside}
    onresize={onClose}
    onblur={onClose}
    onkeydown={(event) => event.key === 'Escape' && onClose()}
/>

{#snippet actionRow(action: MenuAction)}
    <button
        type="button"
        role="menuitem"
        onclick={() => run(action)}
        class="flex w-full items-center gap-2 rounded px-2.5 py-1 text-left text-xs outline-none {action.danger
            ? 'text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10 focus-visible:bg-[var(--color-danger)]/10'
            : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)]'}"
    >
        <Icon icon={action.icon} class="shrink-0 text-sm {action.color ?? (action.danger ? '' : 'text-[var(--color-ink-muted)]')}" />
        <span class="truncate">{action.label}</span>
    </button>
{/snippet}

<div
    bind:this={menuElement}
    role="menu"
    tabindex="-1"
    aria-label="Actions"
    onkeydown={moveFocus}
    oncontextmenu={(event) => event.preventDefault()}
    class="fixed z-[100] w-44 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-1 shadow-xl"
    style="left: {left}px; top: {top}px; outline: none;"
>
    {#each menu.groups as group, index (index)}
        {#if group.title}
            <div class="relative" role="none" onpointerenter={() => (openGroup = index)} onpointerleave={() => (openGroup = null)}>
                <button
                    type="button"
                    role="menuitem"
                    data-group={index}
                    aria-haspopup="menu"
                    aria-expanded={openGroup === index}
                    onclick={() => (openGroup = index)}
                    class="flex w-full items-center gap-2 rounded px-2.5 py-1 text-left text-xs outline-none text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)] {openGroup === index ? 'bg-[var(--color-surface-sunken)]' : ''}"
                >
                    {#if group.icon}<Icon icon={group.icon} class="shrink-0 text-sm text-[var(--color-ink-muted)]" />{/if}
                    <span class="truncate">{group.title}</span>
                    <Icon icon="mdi:chevron-right" class="ml-auto shrink-0 text-sm text-[var(--color-ink-muted)]" />
                </button>
                {#if openGroup === index}
                    <div use:placeSubmenu role="menu" aria-label={group.title} class="absolute -top-1 left-full w-max min-w-40 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-1 shadow-xl">
                        {#each group.actions as action (action.label)}
                            {@render actionRow(action)}
                        {/each}
                    </div>
                {/if}
            </div>
        {:else}
            {#if index > 0}
                <div class="my-1 h-px bg-[var(--color-line)]"></div>
            {/if}
            {#each group.actions as action (action.label)}
                {@render actionRow(action)}
            {/each}
        {/if}
    {/each}
    {#if menu.folder && onFolderColor}
        <div class="my-1 h-px bg-[var(--color-line)]"></div>
        <div class="px-2.5 py-1.5">
            <p class="mb-1.5 text-[11px] font-medium text-[var(--color-ink-muted)]">Color</p>
            <FolderColorPicker color={menu.folder.color} onchange={chooseColor} />
        </div>
    {/if}
</div>

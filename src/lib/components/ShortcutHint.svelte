<script lang="ts">
    import { pendingChordStore, shortcutNoticeStore } from '#lib/ts/editor/keybinds/shortcut-manager';

    const message = $derived($pendingChordStore ? `${$pendingChordStore} was pressed. Waiting for the next key...` : $shortcutNoticeStore);
</script>

{#if message}
    <div
        role="status"
        class="pointer-events-none fixed bottom-12 left-1/2 z-[70] -translate-x-1/2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-1.5 text-xs font-medium text-[var(--color-ink)] shadow-lg"
    >
        {message}
    </div>
{/if}

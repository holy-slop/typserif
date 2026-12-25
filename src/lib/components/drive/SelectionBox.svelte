<script lang="ts">
    import type { Box } from '#lib/ts/drive/selection-box';

    let { box }: { box: Box } = $props();
</script>

<div
    aria-hidden="true"
    class="pointer-events-none absolute z-40 rounded-sm border border-[var(--color-accent)] bg-[var(--color-accent)]/15"
    style="left: {box.left}px; top: {box.top}px; width: {box.right - box.left}px; height: {box.bottom - box.top}px;"
></div>

<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { readDataFile, type DataSheet } from '#lib/ts/data-table/data-file';

	let { name, loadBytes }: { name: string; loadBytes: () => Promise<Uint8Array> } = $props();

	const ROWS_PER_STEP = 300;

	let sheets = $state.raw<DataSheet[]>([]);
	let sheetIndex = $state(0);
	let shownRows = $state(ROWS_PER_STEP);
	let loading = $state(true);
	let problem = $state('');

	let rows = $derived(sheets[sheetIndex]?.rows ?? []);

	function showSheet(index: number) {
		sheetIndex = index;
		shownRows = ROWS_PER_STEP;
	}

	async function load() {
		try {
			sheets = (await readDataFile(name, await loadBytes())).sheets;
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		}
		loading = false;
	}

	void load();
</script>

<div class="flex h-full min-h-0 w-full min-w-0 flex-col self-stretch bg-[var(--color-surface)] text-sm text-[var(--color-ink)]">
	{#if loading}
		<p class="flex flex-1 items-center justify-center gap-2 text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
	{:else if problem || rows.length === 0}
		<p class="flex flex-1 items-center justify-center p-6 text-center text-[var(--color-ink-muted)]">{problem || 'This table is empty.'}</p>
	{:else}
		<div class="min-h-0 flex-1 overflow-auto">
			<table class="border-collapse text-xs">
				<tbody>
					{#each rows.slice(0, shownRows) as row, index (index)}
						<tr class={index === 0 ? 'sticky top-0 bg-[var(--color-surface-muted)] font-semibold' : ''}>
							<td class="select-none border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-2 py-1 text-right font-normal tabular-nums text-[var(--color-ink-muted)]">{index + 1}</td>
							{#each row as cell, column (column)}
								<td class="max-w-80 truncate whitespace-nowrap border border-[var(--color-line)] px-2 py-1" title={cell}>{cell}</td>
							{/each}
						</tr>
					{/each}
				</tbody>
			</table>
			{#if rows.length > shownRows}
				<button type="button" onclick={() => (shownRows += ROWS_PER_STEP)} class="m-3 font-medium text-[var(--color-accent)] hover:underline">Show more rows ({shownRows} of {rows.length})</button>
			{/if}
		</div>
	{/if}
	{#if sheets.length > 1}
		<div class="flex shrink-0 gap-1 overflow-x-auto border-t border-[var(--color-line)] p-1.5">
			{#each sheets as sheet, index (index)}
				<button type="button" onclick={() => showSheet(index)} class="whitespace-nowrap rounded px-2.5 py-1 text-xs {index === sheetIndex ? 'bg-[var(--color-accent-soft)] font-semibold text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}">{sheet.name}</button>
			{/each}
		</div>
	{/if}
</div>

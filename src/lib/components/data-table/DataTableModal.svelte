<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import type { BestValue } from '#lib/ts/data-table/best-values';
	import { isExcelName, readDataFile, type DataFile } from '#lib/ts/data-table/data-file';
	import { linkedCopyPath, saveLinkedCopy, type DataFileStore } from '#lib/ts/data-table/linked-copies';
	import { latexDataTable, typstDataTable } from '#lib/ts/data-table/table-code';
	import { relativePathTo } from '#lib/ts/editor/insert';
	import DataColumnPicker from './DataColumnPicker.svelte';

	let { store, syntax, activePath, onInsert, onClose }: {
		store: DataFileStore;
		syntax: 'typst' | 'latex';
		activePath: string;
		onInsert: (code: string) => void;
		onClose: () => void;
	} = $props();

	let paths = $state.raw<string[]>([]);
	let path = $state('');
	let file = $state.raw<DataFile | null>(null);
	let sheetIndex = $state(0);
	let hasHeader = $state(true);
	let columns = $state.raw<number[]>([]);
	let best = $state.raw<Map<number, BestValue>>(new Map());
	let caption = $state('');
	let busyMessage = $state('Loading files...');
	let problem = $state('');

	let sheet = $derived(file?.sheets[sheetIndex]);
	let rows = $derived(sheet?.rows ?? []);
	let canInsert = $derived(!busyMessage && columns.length > 0 && rows.length > (hasHeader ? 1 : 0));
	let copyName = $derived(isExcelName(path) && sheet ? (linkedCopyPath(path, sheet.name).split('/').pop() ?? '') : '');

	async function run<Result>(message: string, task: () => Promise<Result>): Promise<Result | null> {
		let result: Result | null = null;
		busyMessage = message;
		problem = '';
		try {
			result = await task();
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		}
		busyMessage = '';
		return result;
	}

	function showSheet(index: number) {
		sheetIndex = index;
		columns = (file?.sheets[index]?.rows[0] ?? []).map((_, column) => column);
		best = new Map();
	}

	const openFile = (chosen: string) =>
		run('Reading the file...', async () => {
			file = null;
			path = chosen;
			file = await readDataFile(chosen, await store.read(chosen));
			showSheet(Math.max(0, file.sheets.findIndex((candidate) => candidate.rows.length > 0)));
		});

	async function addFile() {
		const added = await run('Adding the file...', async () => {
			const path = await store.addFile();
			if (path) paths = await store.list();
			return path;
		});
		if (added) await openFile(added);
	}

	const insert = () =>
		run('Inserting...', async () => {
			if (!file || !sheet) return;
			let source = path;
			if (syntax === 'typst') {
				if (isExcelName(path)) source = await saveLinkedCopy(store, path, sheet.name, rows);
				await store.attach?.(source);
			}
			const choices = { path: relativePathTo(activePath, source), rows, delimiter: file.delimiter, hasHeader, columns, best, caption: caption.trim() };
			onInsert(syntax === 'latex' ? latexDataTable(choices) : typstDataTable(choices));
		});

	onMount(() =>
		run('Loading files...', async () => {
			paths = await store.list();
		})
	);
</script>

<Modal title="Table from CSV or Excel" icon="mdi:table-arrow-down" width="max-w-3xl" onclose={onClose}>
	<div class="flex flex-col gap-3 text-sm">
		<div class="flex flex-wrap items-center gap-2">
			<select value={path} disabled={!!busyMessage || paths.length === 0} onchange={(event) => openFile(event.currentTarget.value)} aria-label="Data file" class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] py-1.5 pl-2 pr-7 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none min-w-48 flex-1">
				<option value="" disabled>{paths.length === 0 ? `No CSV or Excel files in ${store.place}` : 'Choose a file'}</option>
				{#each paths as candidate (candidate)}
					<option value={candidate}>{candidate}</option>
				{/each}
			</select>
			{#if file && file.sheets.length > 1}
				<select value={sheetIndex} onchange={(event) => showSheet(Number(event.currentTarget.value))} aria-label="Sheet" class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] py-1.5 pl-2 pr-7 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none max-w-48">
					{#each file.sheets as candidate, index (index)}
						<option value={index}>{candidate.name}</option>
					{/each}
				</select>
			{/if}
			<button type="button" onclick={addFile} disabled={!!busyMessage} class="flex items-center gap-1.5 rounded-md border border-[var(--color-line)] px-3 py-1.5 text-sm font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] disabled:opacity-50">
				<Icon icon="mdi:upload" class="text-base" />
				Add file
			</button>
		</div>

		{#if problem}
			<p role="alert" class="text-[var(--color-danger)]">{problem}</p>
		{/if}

		{#if busyMessage}
			<p class="flex items-center gap-2 text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> {busyMessage}</p>
		{:else if file && rows.length === 0}
			<p class="py-6 text-center text-[var(--color-ink-muted)]">This {copyName ? 'sheet' : 'file'} is empty.</p>
		{/if}

		{#if file && rows.length > 0}
			<DataColumnPicker {rows} {hasHeader} bind:columns bind:best />
			<div class="flex flex-wrap items-center gap-3">
				<label class="flex items-center gap-2 text-[var(--color-ink-muted)]">
					<input type="checkbox" bind:checked={hasHeader} />
					First row is a header
				</label>
				<input bind:value={caption} placeholder="Caption (optional)" aria-label="Caption" class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] py-1.5 pl-2 pr-7 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none min-w-48 flex-1" />
				<button type="button" onclick={insert} disabled={!canInsert} class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90 disabled:opacity-50">Insert table</button>
			</div>
			<p class="text-xs text-[var(--color-ink-muted)]">
				{#if syntax === 'latex'}
					LaTeX tables hold the current values. Insert the table again after the file changes.
				{:else if copyName}
					The sheet is saved as {copyName}, which follows the Excel file. Change the numbers in Excel, not in the copy.
				{:else if !file.hasEvenRows}
					Some rows have more cells than others. Typst cannot read this file until every row has the same number.
				{:else}
					The table follows the file. When the file changes, so does the table.
				{/if}
			</p>
		{/if}
	</div>
</Modal>

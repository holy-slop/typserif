<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import { buildFigureGrid, defaultZoom, type GridSyntax } from '#lib/ts/editor/figures/figure-grid';
	import type { GridImage, GridImageSource } from '#lib/ts/editor/figures/grid-images';
	import ZoomAreaPicker from './ZoomAreaPicker.svelte';

	let { source, syntax, documentText, onInsert, onClose }: {
		source: GridImageSource;
		syntax: GridSyntax;
		documentText: string;
		onInsert: (code: string) => void;
		onClose: () => void;
	} = $props();

	const MAX_SHOWN = 80;

	let images = $state.raw<GridImage[]>([]);
	let previews = $state<Record<string, string>>({});
	let chosen = $state<{ image: GridImage; note: string }[]>([]);
	let search = $state('');
	let columns = $state(2);
	let caption = $state('');
	let label = $state('');
	let useZoom = $state(false);
	let zoom = $state({ ...defaultZoom });
	let loading = $state(true);
	let inserting = $state(false);
	let problem = $state('');

	let shown = $derived(images.filter((image) => image.name.toLowerCase().includes(search.trim().toLowerCase())).slice(0, MAX_SHOWN));
	let chosenKeys = $derived(chosen.map(({ image }) => image.key));

	$effect(() => {
		let current = true;
		void source.loadPreviews(shown, () => current, (image, preview) => (previews[image.key] = preview));
		return () => (current = false);
	});

	onMount(async () => {
		try {
			images = await source.load();
		} catch (error) {
			problem = (error as Error).message ?? String(error);
		}
		loading = false;
	});

	function toggle(image: GridImage) {
		if (chosenKeys.includes(image.key)) chosen = chosen.filter((entry) => entry.image.key !== image.key);
		else chosen = [...chosen, { image, note: '' }];
	}

	function moveUp(index: number) {
		const next = [...chosen];
		[next[index - 1], next[index]] = [next[index], next[index - 1]];
		chosen = next;
	}

	async function insert() {
		if (inserting) return;
		inserting = true;
		problem = '';
		try {
			const cells = [];
			for (const { image, note } of chosen) cells.push({ imageCode: source.build(await image.choose()), note });
			onInsert(buildFigureGrid({ syntax, cells, columns, caption, label, zoom: useZoom && syntax === 'typst' ? { ...zoom } : null }, documentText));
		} catch (error) {
			problem = (error as Error).message ?? String(error);
		}
		inserting = false;
	}
</script>

<Modal title="Figure grid" icon="mdi:view-grid-outline" width="max-w-2xl" onclose={onClose}>
	<div class="flex max-h-[70vh] flex-col gap-3 overflow-y-auto pr-1">
		<input type="search" bind:value={search} placeholder="Search images" aria-label="Search images" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
		{#if loading}
			<p class="text-sm text-[var(--color-ink-muted)]">Loading images...</p>
		{:else if shown.length === 0}
			<p class="py-4 text-center text-sm text-[var(--color-ink-muted)]">{images.length === 0 ? 'No images yet.' : 'No images match your search.'}</p>
		{:else}
			<div class="grid max-h-52 shrink-0 grid-cols-3 gap-2 overflow-y-auto sm:grid-cols-6">
				{#each shown as image (image.key)}
					{@const position = chosenKeys.indexOf(image.key)}
					<button
						type="button"
						aria-pressed={position >= 0}
						title={image.name}
						onclick={() => toggle(image)}
						class="relative flex aspect-square items-center justify-center overflow-hidden rounded-md border bg-[var(--color-surface-muted)] {position >= 0 ? 'border-[var(--color-accent)] ring-2 ring-[var(--color-accent)]/30' : 'border-[var(--color-line)]'}"
					>
						{#if previews[image.key]}
							<img src={previews[image.key]} alt={image.name} class="max-h-full max-w-full object-contain" />
						{:else}
							<span class="px-1 text-[10px] text-[var(--color-ink-muted)]">{image.name}</span>
						{/if}
						{#if position >= 0}
							<span class="absolute left-1 top-1 rounded bg-[var(--color-accent)] px-1.5 text-[10px] font-semibold text-white">{position + 1}</span>
						{/if}
					</button>
				{/each}
			</div>
		{/if}

		{#each chosen as entry, index (entry.image.key)}
			<div class="flex items-center gap-2 text-xs">
				<span class="w-40 truncate" title={entry.image.name}>{index + 1}. {entry.image.name}</span>
				<input bind:value={entry.note} placeholder="Text under this image (optional)" aria-label="Text under {entry.image.name}" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none flex-1" />
				<button type="button" class="flex h-6 w-6 items-center justify-center rounded text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] disabled:opacity-40" aria-label="Move {entry.image.name} up" disabled={index === 0} onclick={() => moveUp(index)}><Icon icon="mdi:arrow-up" /></button>
				<button type="button" class="flex h-6 w-6 items-center justify-center rounded text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] disabled:opacity-40" aria-label="Remove {entry.image.name}" onclick={() => toggle(entry.image)}><Icon icon="mdi:close" /></button>
			</div>
		{/each}

		<div class="grid grid-cols-[5rem_1fr_9rem] gap-2 text-xs text-[var(--color-ink-muted)]">
			<label class="flex flex-col gap-0.5">Columns<input type="number" min="1" max="8" bind:value={columns} class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" /></label>
			<label class="flex flex-col gap-0.5">Caption<input bind:value={caption} placeholder="optional" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" /></label>
			<label class="flex flex-col gap-0.5">Label<input bind:value={label} placeholder="fig:results" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" /></label>
		</div>

		{#if syntax === 'typst'}
			<label class="flex items-center gap-2 text-sm">
				<input type="checkbox" bind:checked={useZoom} />
				Zoom into the same area of every image
			</label>
			{#if useZoom}
				<ZoomAreaPicker bind:zoom preview={chosen.length > 0 ? (previews[chosen[0].image.key] ?? null) : null} />
			{/if}
		{/if}
		{#if problem}<p role="alert" class="text-sm text-[var(--color-danger)]">{problem}</p>{/if}
	</div>

	{#snippet footer()}
		<button type="button" class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90 disabled:opacity-50" disabled={chosen.length === 0 || inserting || !(columns >= 1 && columns <= 8)} onclick={insert}>
			{inserting ? "Inserting..." : `Insert ${chosen.length} images`}
		</button>
	{/snippet}
</Modal>

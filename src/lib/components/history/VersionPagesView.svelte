<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { pairPages } from '#lib/ts/review/page-compare';

	let { loadBefore, loadAfter, beforeLabel, afterLabel }: {
		loadBefore: () => Promise<string[]>;
		loadAfter: () => Promise<string[]>;
		beforeLabel: string;
		afterLabel: string;
	} = $props();

	let before = $state.raw<string[]>([]);
	let after = $state.raw<string[]>([]);
	let problems = $state<string[]>([]);
	let loading = $state(true);
	let changedOnly = $state(true);
	let overlay = $state(false);

	let pairs = $derived(pairPages(before, after));
	let changedCount = $derived(pairs.filter((pair) => pair.changed).length);
	let shownPairs = $derived(changedOnly ? pairs.filter((pair) => pair.changed) : pairs);

	const imageUrls = new Map<string, string>();

	function imageUrl(svg: string) {
		let url = imageUrls.get(svg);
		if (!url) {
			url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
			imageUrls.set(svg, url);
		}
		return url;
	}

	async function pagesOf(load: () => Promise<string[]>, label: string) {
		try {
			return await load();
		} catch (error) {
			problems.push(`${label}: ${error instanceof Error ? error.message : String(error)}`);
			return [];
		}
	}

	onMount(async () => {
		[before, after] = await Promise.all([pagesOf(loadBefore, beforeLabel), pagesOf(loadAfter, afterLabel)]);
		loading = false;
	});

	onDestroy(() => {
		for (const url of imageUrls.values()) URL.revokeObjectURL(url);
	});
</script>

{#snippet page(svg: string | null, number: number | null, side: string)}
	<figure class="min-w-0">
		<figcaption class="mb-1 text-[11px] text-[var(--color-ink-muted)]">{side}{number === null ? "" : `, page ${number + 1}`}</figcaption>
		{#if svg}
			<img src={imageUrl(svg)} alt="{side}, page {(number ?? 0) + 1}" class="w-full border border-[var(--color-line)] bg-white" />
		{:else}
			<div class="flex h-32 items-center justify-center border border-dashed border-[var(--color-line)] text-xs text-[var(--color-ink-muted)]">No page</div>
		{/if}
	</figure>
{/snippet}

{#if loading}
	<p class="text-sm text-[var(--color-ink-muted)]">Rendering both versions...</p>
{:else if problems.length > 0}
	{#each problems as problem (problem)}
		<p role="alert" class="mb-2 text-sm text-[var(--color-danger)]">{problem}</p>
	{/each}
	<p class="text-sm text-[var(--color-ink-muted)]">Pages can only be compared when both versions compile.</p>
{:else}
	<div class="mb-3 flex flex-wrap items-center gap-4 text-xs text-[var(--color-ink-muted)]">
		<span>{changedCount} of {pairs.length} {pairs.length === 1 ? 'page' : 'pages'} changed</span>
		<label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={changedOnly} /> Changed pages only</label>
		<label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={overlay} /> Overlay</label>
		{#if overlay}<span>Anything that is not white is different.</span>{/if}
	</div>
	<div class="flex flex-col gap-6">
		{#each shownPairs as pair (`${pair.before}-${pair.after}`)}
			{@const beforePage = pair.before === null ? null : before[pair.before]}
			{@const afterPage = pair.after === null ? null : after[pair.after]}
			{#if overlay && beforePage && afterPage}
				<figure class="mx-auto w-full max-w-3xl">
					<figcaption class="mb-1 text-[11px] text-[var(--color-ink-muted)]">Page {(pair.after ?? 0) + 1}</figcaption>
					<div class="relative isolate border border-[var(--color-line)] bg-white invert">
						<img src={imageUrl(beforePage)} alt="" class="w-full bg-white" />
						<img src={imageUrl(afterPage)} alt="Differences on page {(pair.after ?? 0) + 1}" class="absolute left-0 top-0 w-full bg-white mix-blend-difference" />
					</div>
				</figure>
			{:else}
				<div class="grid grid-cols-2 gap-4">
					{@render page(beforePage, pair.before, beforeLabel)}
					{@render page(afterPage, pair.after, afterLabel)}
				</div>
			{/if}
		{:else}
			<p class="py-8 text-center text-sm text-[var(--color-ink-muted)]">The pages look the same.</p>
		{/each}
	</div>
{/if}

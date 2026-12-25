<script lang="ts">
	import { onMount } from 'svelte';
	import Modal from '#lib/components/Modal.svelte';
	import { buildNotationTable, findSymbols, type MathSyntax, type NotationSymbol } from '#lib/ts/editor/figures/notation';

	let { loadTexts, syntax, onInsert, onClose }: {
		loadTexts: () => Promise<string[]>;
		syntax: MathSyntax;
		onInsert: (code: string) => void;
		onClose: () => void;
	} = $props();

	let symbols = $state<(NotationSymbol & { included: boolean })[]>([]);
	let caption = $state('');
	let loading = $state(true);
	let included = $derived(symbols.filter((symbol) => symbol.included));

	onMount(async () => {
		const texts = await loadTexts().catch(() => []);
		symbols = findSymbols(texts, syntax).map((symbol) => ({ ...symbol, included: true }));
		loading = false;
	});

	function setAll(value: boolean) {
		symbols = symbols.map((symbol) => ({ ...symbol, included: value }));
	}
</script>

<Modal title="Notation table" icon="mdi:sigma" width="max-w-xl" onclose={onClose}>
	<div class="flex flex-col gap-3">
		{#if loading}
			<p class="text-sm text-[var(--color-ink-muted)]">Reading the math...</p>
		{:else if symbols.length === 0}
			<p class="py-4 text-center text-sm text-[var(--color-ink-muted)]">There is no math in these files yet.</p>
		{:else}
			<div class="flex items-center gap-3 text-xs text-[var(--color-ink-muted)]">
				<span class="flex-1">Choose the symbols to list and say what they mean.</span>
				<button type="button" class="hover:underline" onclick={() => setAll(true)}>Select all</button>
				<button type="button" class="hover:underline" onclick={() => setAll(false)}>Select none</button>
			</div>
			<div class="max-h-[50vh] overflow-y-auto pr-1">
				{#each symbols as symbol (symbol.code)}
					<div class="flex items-center gap-2 py-1 text-sm">
						<input type="checkbox" bind:checked={symbol.included} aria-label="List {symbol.code}" />
						<code class="w-32 truncate" title={symbol.code}>{symbol.code}</code>
						<span class="w-14 text-right text-[11px] tabular-nums text-[var(--color-ink-muted)]">{symbol.uses} {symbol.uses === 1 ? 'use' : 'uses'}</span>
						<input bind:value={symbol.meaning} disabled={!symbol.included} placeholder="Meaning" aria-label="Meaning of {symbol.code}" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none flex-1" />
					</div>
				{/each}
			</div>
			<input bind:value={caption} placeholder="Caption (optional)" aria-label="Caption" class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
		{/if}
	</div>

	{#snippet footer()}
		<button type="button" class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90 disabled:opacity-50" disabled={included.length === 0} onclick={() => onInsert(buildNotationTable(included, syntax, caption))}>Insert table</button>
	{/snippet}
</Modal>

<script lang="ts">
	import Modal from '../Modal.svelte';
	import { modalCancelClass, modalConfirmClass } from '#lib/ts/ui/modal';

	let {
		names,
		folder,
		onreplace,
		onkeepboth,
		onclose
	}: {
		names: string[];
		folder: string;
		onreplace: () => void;
		onkeepboth: () => void;
		onclose: () => void;
	} = $props();

	const SHOWN_NAMES = 6;
	let place = $derived(folder ? `in ${folder}` : 'in this project');
	let shown = $derived(names.slice(0, SHOWN_NAMES));
	let hidden = $derived(names.length - shown.length);
</script>

<Modal title={names.length === 1 ? 'Replace file?' : `Replace ${names.length} files?`} icon="mdi:file-replace-outline" {onclose}>
	{#if names.length === 1}
		<p class="text-sm leading-relaxed text-[var(--color-ink)]">
			<span class="font-semibold break-all">{names[0]}</span> already exists {place}.
		</p>
	{:else}
		<p class="text-sm leading-relaxed text-[var(--color-ink)]">These files already exist {place}:</p>
		<ul class="mt-2 space-y-0.5 text-sm font-semibold text-[var(--color-ink)]">
			{#each shown as name (name)}
				<li class="break-all">{name}</li>
			{/each}
			{#if hidden > 0}
				<li class="font-normal text-[var(--color-ink-muted)]">and {hidden} more</li>
			{/if}
		</ul>
	{/if}
	<p class="mt-2 text-sm leading-relaxed text-[var(--color-ink-muted)]">
		Replacing overwrites {names.length === 1 ? 'it' : 'them'} for everyone. Keeping both uploads {names.length === 1 ? 'a numbered copy' : 'numbered copies'} instead.
	</p>

	{#snippet footer()}
		<button class={modalCancelClass} onclick={onclose}>Cancel</button>
		<button class={modalCancelClass} onclick={onkeepboth}>Keep both</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class={modalConfirmClass('accent')} onclick={onreplace}>Replace</button>
	{/snippet}
</Modal>

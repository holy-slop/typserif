<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import DataTableView from '#lib/components/data-table/DataTableView.svelte';
	import { isDataName } from '#lib/ts/data-table/data-file';
	import { readFileContent, type FileContent } from '#lib/ts/file-view/file-content';
	import ArchiveView from './ArchiveView.svelte';
	import WordDocumentView from './WordDocumentView.svelte';

	let { name, loadBytes, onText = undefined }: {
		name: string;
		loadBytes: () => Promise<Uint8Array>;
		onText?: () => void;
	} = $props();

	let content = $state.raw<FileContent | null>(null);
	let problem = $state('');

	async function load() {
		try {
			const loaded = await readFileContent(name, await loadBytes());
			if (onText && loaded.kind === 'text' && !loaded.isShortened) onText();
			else content = loaded;
		} catch (error) {
			problem = error instanceof Error ? error.message : String(error);
		}
	}

	if (!isDataName(name)) void load();
</script>

{#snippet message(icon: string, text: string)}
	<div class="flex h-full flex-col items-center justify-center gap-3 p-6 text-center text-sm text-[var(--color-ink-muted)]">
		<Icon {icon} class="text-4xl" />
		<p>{text}</p>
	</div>
{/snippet}

{#if isDataName(name)}
	<DataTableView {name} {loadBytes} />
{:else}
	<div class="h-full min-h-0 w-full min-w-0 self-stretch overflow-auto bg-[var(--color-surface)]">
		{#if problem}
			{@render message('mdi:file-alert-outline', problem)}
		{:else if !content}
			{@render message('mdi:file-clock-outline', 'Loading...')}
		{:else if content.kind === 'word'}
			<WordDocumentView blocks={content.blocks} />
		{:else if content.kind === 'archive'}
			<ArchiveView items={content.items} />
		{:else if content.kind === 'text'}
			<pre class="whitespace-pre-wrap break-words px-6 py-4 font-mono text-xs leading-relaxed text-[var(--color-ink)]">{content.text}</pre>
			{#if content.isShortened}
				<p class="px-6 pb-4 text-xs text-[var(--color-ink-muted)]">This file is long, so only the first part is shown.</p>
			{/if}
		{:else}
			{@render message('mdi:file-hidden', 'This type of file cannot be shown here.')}
		{/if}
	</div>
{/if}

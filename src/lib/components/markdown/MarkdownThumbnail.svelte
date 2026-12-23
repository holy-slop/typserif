<script lang="ts">
	import type { Snippet } from 'svelte';
	import { loadTextFile } from '#lib/ts/drive/text-files';
	import { renderMarkdown } from '#lib/ts/editor/markdown-preview';
	import { whenVisible } from '#lib/ts/ui/when-visible';
	import MarkdownArticle from './MarkdownArticle.svelte';

	let { fileId, fallback }: { fileId: string; fallback: Snippet } = $props();

	const SHOWN_CHARACTERS = 4000;
	const THUMBNAIL_ZOOM = 0.65;

	let html = $state('');

	async function load() {
		try {
			const file = await loadTextFile(fileId);
			html = renderMarkdown(file.content.slice(0, SHOWN_CHARACTERS));
		} catch {
			html = '';
		}
	}
</script>

<div class="absolute inset-0 flex items-center justify-center" use:whenVisible={load}>
	{#if html.trim()}
		<div inert class="thumbnail absolute inset-0 overflow-hidden bg-[var(--color-surface)] px-4 py-3">
			<MarkdownArticle {html} zoom={THUMBNAIL_ZOOM} />
		</div>
	{:else}
		{@render fallback()}
	{/if}
</div>

<style>
	.thumbnail :global(img) {
		display: none;
	}
</style>

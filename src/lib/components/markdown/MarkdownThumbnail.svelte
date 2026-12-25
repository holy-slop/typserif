<script lang="ts">
	import type { Snippet } from 'svelte';
	import { driveImageUrl, loadDriveImages } from '#lib/ts/drive/drive-images';
	import { loadTextFile } from '#lib/ts/drive/text-files';
	import { renderMarkdown } from '#lib/ts/editor/markdown-preview';
	import { whenVisible } from '#lib/ts/ui/when-visible';
	import MarkdownArticle from './MarkdownArticle.svelte';

	let { fileId, fallback }: { fileId: string; fallback: Snippet } = $props();

	const SHOWN_CHARACTERS = 4000;
	const THUMBNAIL_ZOOM = 0.65;

	let html = $state('');

	async function showImages(content: string) {
		const loaded = await loadDriveImages(fileId).catch(() => null);
		if (loaded) html = renderMarkdown(content, (href) => driveImageUrl(loaded.images, loaded.file_path, href));
	}

	async function load() {
		try {
			const file = await loadTextFile(fileId);
			const content = file.content.slice(0, SHOWN_CHARACTERS);
			html = renderMarkdown(content);
			if (html.includes('<img')) await showImages(content);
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
	.thumbnail :global(img:not([src])) {
		display: none;
	}
</style>
